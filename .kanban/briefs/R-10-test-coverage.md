# Review brief R-10 — facet: test-coverage

You review ONE facet of card R-10. You do not fix anything; you do not commit.

## The card
## Story

As the developer, I want every engine difference answered by the engine kind, so that adding an engine is a compiler-guided change instead of a hunt for `is_kv` branches.

## Scope

- new `src/engine/mod.rs` (+ `pub mod engine;` in `lib.rs`)
- `store/profiles.rs` re-exports `Kind`
- `ui/run_gate.rs`: `decide(kind, …)` replaces `decide` and `decide_kv`; its callers

## Out of scope

- replacing `is_kv` call sites (R-11)
- the Elastic variant (R-18)
- Backend changes (R-12)

## Acceptance criteria

- [ ] `engine::Kind { Mssql, Redis }` with `ALL`, `label`, `parse`, `display`, `caps`, `default_port`, `check_read_only` as in the architecture (Elastic comes in R-18); `store::profiles::Kind` is a re-export, every existing use compiles unchanged
- [ ] `caps()`: Mssql all true; Redis all false (table tested)
- [ ] `check_read_only`: Mssql = `sql::readonly::check_read_only`; Redis = every non-empty line parsed with `kv::command::parse_line` and checked with `kv::readonly::check_read_only`, a parse error counts as a write
- [ ] `run_gate::decide(kind, script, read_only, override_on, confirm_writes)`; `decide_kv` is gone; the existing `decide`/`decide_kv` tests pass on the new signature
- [ ] the profile form's port default uses `Kind::default_port` (no `Kind::` match left in `ui/profiles.rs` for ports)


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

# R-10 review — test-coverage (round 1)

Ran `cargo test -q`: 898 lib tests pass.

Findings:

- src/engine/mod.rs:96 (`check_kv_script`, blank-line skip) — no test. `parse_line("")` yields no args and `kv::readonly::check_read_only(&[])` returns `Err("empty command")`. Dropping the `is_empty()` skip would make `"GET a\n\nGET b"`, a trailing newline or an indented blank line count as writes and prompt a confirm on every read-only script. No test has a blank line, so this regression passes the suite. AC 3 says "every non-empty line". Add `Kind::Redis.check_read_only("GET a\n\n  \nGET b\n")` → Ok.
- src/engine/mod.rs:79 (`Kind::check_read_only`) — the AC 3 contract has no direct test on the method. The only coverage is indirect through `decide` in `run_gate`. Missing in `engine::tests`:
  - Mssql delegates to the SQL classifier (`SELECT 1` Ok, `DELETE FROM t` Err).
  - Redis all-read multi-line script → Ok.
  - Redis write on a later line → Err with that command's reason.
  - Empty script on both kinds.
  A swapped match arm or a first-line-only loop would pass the suite as it stands, because the `decide` tests only cover single or two-line scripts with the write on line 2 (`kv_override_asks_with_the_redis_reason`).
- src/ui/app/run.rs:171 (`App::kind`, default fallback) and the call in the explain/actual-plan path at :203 — the kind is now taken from the link. No test shows that `gate_for` or the plan path routes a Redis profile to the Redis classifier. The old `is_kv()` branch had the same gap. Replacing `self.kind(profile_id)` with `Kind::default()` would be undetected. This is the real behaviour change of the card. If `App` is hard to build in a test, extract the pure `kind` lookup, or accept as a known gap.

Not findings:

- The caps table test is a full table for both kinds (AC 2 ok).
- Label round-trip and `default_port` tests are fine. The store tests pin the literal `"mssql"` label, so the label stays stable.
- The `decide`/`decide_kv` tests were all ported to the new signature, with the Redis cases on `Kind::Redis` (AC 4 ok).
- The port-switch tests in `ui/profiles.rs` still cover `Kind::default_port` (AC 5 ok).

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
