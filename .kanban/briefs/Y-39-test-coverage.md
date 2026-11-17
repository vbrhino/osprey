# Review brief Y-39 — facet: test-coverage

You review ONE facet of card Y-39. You do not fix anything; you do not commit.

## The card
## Story

As a user opening a Redis key, I want its type, length, TTL, memory and encoding above the value, so that I see at a glance how big and how long-lived it is.

## Scope

- a header row under the strip: key glyph + key name, then pills: type (glyph in its tone), length (`2 fields`, `3 items`, `118 B`), TTL (`no TTL` or a live countdown `expires in 4m 12s` computed from `PTTL` and the open time, no polling), `MEMORY USAGE` (human bytes), `OBJECT ENCODING` (weak)
- the four reads go in one pipeline when the key opens and on Refresh
- a read the login may not run (`NOPERM`) shows its pill as `n/a` and does not fail the others

## Out of scope

- per-type body (Y-41)

## Acceptance criteria

- [ ] live: `shop:customer:1` shows `hash`, `2 fields`, `no TTL`, a byte size and `listpack`
- [ ] live: a key the test sets with `PX 60000` shows `expires in` with a value between 50 s and 60 s
- [ ] test: a `NOPERM` reply to `MEMORY USAGE` gives `n/a` for that pill only
- [ ] test: the header asks once per open/refresh, never per frame


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# Y-39 review r1 — test-coverage

Read `git diff build...HEAD`. Did not run cargo (read-only review).

## Findings

1. `src/ui/app/tests/redis.rs` `the_header_of_a_key_is_asked_once_when_it_opens_and_drawn_every_frame` — the "never per frame" half cannot fail. `show_key_header`/`key_header::show` have no access to the command channel, so no bug in this change could make a frame send `ReadKey`. The test only repeats what the type system already guarantees. The "once per open" half only asserts that `open_key` sends one `ReadKey`, which was already true before Y-39. Why it matters: the AC "asks once per open/refresh" looks covered here and is not.
2. No test for "per refresh". Refresh clears `key.header` (`tabs.rs` hunk `key.header = None`) and the next `KeyHeader` event refills it. Nothing asserts that Refresh resets the header, sends one new `ReadKey`, and then shows the new figures rather than the old ones. A bug that dropped the reset, or never reset it, passes every test. Add an app test: open, ship header A, refresh, assert the old header is gone and one `ReadKey` was sent, ship header B, assert B is drawn.
3. No test that the four reads go in one pipeline (card scope, AC 4 spirit). `read_header` could issue four `run_line` calls and every test would still pass. The live tests only check the values. At minimum, a unit test that `header_commands` is what `read_header` feeds a single `redis::pipe()` is impossible as written, because the pipeline is inline. Either extract the pipeline build into a testable fn or count round trips live (for example `INFO commandstats` or `MONITOR`).
4. NOPERM is tested only on the pure parse layer, on the `MEMORY USAGE` slot, and only through a hand-built `Value`. Nothing exercises `pipe().ignore_errors().query::<Vec<Value>>` returning a per-command error as a `Value` instead of failing the whole pipeline. That is the actual mechanism behind the AC, and it lives in `worker.rs::read_header`. If the redis crate version turned that into an `Err`, the whole header would fail and every test would stay green. Needs a live test with a restricted ACL user (`-@all +get +hlen +pttl ...` without `memory`), or a worker test over a fake connection.
5. `src/kv/reply.rs` `a_refused_header_read_costs_only_its_own_figure` refuses only `MEMORY USAGE`. A refused `PTTL` (→ `Ttl::Unknown` → `n/a`), a refused `OBJECT ENCODING` (→ `None`) and a refused count (→ `None`) are separate branches in `ttl_of`/`encoding_of`/`count_of` and have no case. The AC says "that pill only"; the test would pass if `PTTL` errors broke the other figures.
6. `src/ui/app/tests/redis.rs` `the_key_header_shows_every_figure_…` — the app-level test covers `n/a` only for memory. The TTL pill is drawn with `Ttl::Never` only, so a regression in the wiring of `Ttl::Left` or `Ttl::Unknown` into the drawn pill (for example swapped arguments) is not caught. No app-level assertion for "expires in" either. The pure `ttl_text` test covers the text, not that `show` uses it with `read_at`.
7. No test that a `KeyHeader` event for a stale or foreign `query_id` is dropped (`file_key_header` goes through `tabs.running(profile_id, query_id)`). A header from a replaced read would overwrite the new key's row. A sibling test exists for pages? If so, copy it for the header.
8. `src/ui/key_header.rs` tests: `length_text` is not tested for `list`, `zset`, `stream`, upper-case kinds (`kind.to_ascii_lowercase()` is there for a reason) or `Some(0)`. `countdown` boundaries have no case: exactly 60 s (`1m 00s`), 3 599 s versus 3 600 s (`59m 59s` / `1h 00m`), and a `div_ceil` that rolls over to the next unit. `kind_mark` (pure, per-type glyph/tone) and the empty-kind → `n/a` pill have no test; an unknown kind falling to the plain mark is stated in the doc comment and never asserted.
9. `the_ttl_pill_counts_down…` has an ordering trap: `Duration::from_secs(301)` against 300 000 ms asserts `expired`, but `Ttl::Left(0)` (PTTL 0) and exactly-at-expiry (`elapsed == ms`) are not covered. The `left == 0` branch is the only guard between the countdown and `0s`.
10. Live AC 1 (`shop:customer:1`): `header.kind == "hash"` is asserted against the value the test itself passed in (`read_key(..., "hash", ...)`), so it checks nothing. Harmless, but it is trivia. Live AC 2 asserts the raw ms range instead of the `expires in` text; acceptable only because `ttl_text` is covered separately. Fine, no action beyond noting the pill text is never produced from a live header.

## Summary

The pure formatters and the reply parser are well covered. The two behaviours the card names as test ACs are the weak spots. "Once per open/refresh" has one vacuous test, and refresh has none. "NOPERM → n/a for that pill only" is proven only on a hand-made `Value` for one of four slots, and the mechanism (`ignore_errors` pipeline) is never exercised.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
