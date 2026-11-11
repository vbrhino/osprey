# Review brief Q-23 — facet: test-coverage

You review ONE facet of card Q-23. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want Redis profiles next to my SQL Server profiles, browsing keys and running commands in tabs, so that one tool covers both.

## Scope

- `src/ui/link.rs`: `Backend::Kv(KvHandle)`, `Link.keys`
- `src/ui/app/**`: connect, run, cancel and tree for Redis links
- `src/ui/conn_tree.rs`: key tree under an open Redis profile

## Out of scope

- AI, Explain, completion, palette for Redis (shown disabled with a tooltip)

## Acceptance criteria

- [ ] connecting a Redis profile spawns `kv::worker` (injected spawner in tests) and sends `KvCommand::Connect(KvConfig::from_conn(..))`; a bad database index shows the error in the tree
- [ ] Run in a tab bound to a Redis profile sends `KvCommand::Execute` through the same run gate (the classifier for `decide` is `kv::readonly` on each line: a refused line on a read-only profile opens the override dialog; confirm-before-write as for SQL) — tested
- [ ] the tree shows the key tree under an open Redis profile; `Open(key)` → `tabs.open_key(p, key)` with `view_command(key, type)` and runs it
- [ ] Explain, the AI request buttons, completion and Ctrl+P are disabled for Redis tabs
- [ ] history records Redis commands under the Redis `DbKey`
- [ ] a live check by the overseer: connect to 127.0.0.1:16379, browse, open a hash key, run `GET` and refuse `SET` on a read-only profile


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

# Q-23 review — test-coverage, round 1

Scope: `git diff build...HEAD` (68a457b..60bcb50). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all green (845 passed).

## Findings

1. `src/ui/app/tests/redis.rs:278-319` (Ctrl+P part) — the assertion cannot fail; the behaviour it claims to test is missing. `show_search` (`src/ui/app.rs:749`) has no Redis guard, so Ctrl+P opens the palette on a Redis tab. The test passes only because egui draws a new `Window` invisibly on its first frame (sizing pass), so the hint is never in that frame's shapes. Probe in a scratch copy: same setup, Ctrl+P frame, then one empty frame → `"table, view, procedure…"` is drawn. AC 4 ("Ctrl+P disabled for Redis tabs") is unmet and its test hides that. Fix: guard `show_search` on `tab_is_kv()`, assert on a second frame (or on palette state), and check that the same two-frame assertion does show the hint on a SQL tab so it can fail.

2. `src/ui/app/panels.rs:255-265` — completion off for Redis (`objects = &[]`) and the editor's Explain button interception have no test. The Explain test calls `app.explain` directly, so it covers only the guard in `run.rs:186`; dropping the `panels.rs` branch, or feeding `cached_objects` to a Redis editor, breaks nothing. AC 4 lists completion and the Explain button explicitly.

3. `src/ui/app/connection.rs:227` — `disconnect_link` on a Redis link (`KvCommand::Disconnect`) is untested. `send_to` silently drops SQL commands on a Kv link (`Backend::Kv(_) => false`), so routing a Redis disconnect through the SQL path would leave the Redis connection open with no error. One test: open Redis, disconnect, assert `KvCommand::Disconnect` on the fake thread and no link left.

4. `src/ui/app/run.rs:465-476` — cancel on a Redis tab is untested (scope: "connect, run, cancel"). Nothing asserts that cancelling a running Redis query sets the `KvHandle.cancel` flag. A wrong `Backend::Kv` arm in `Link::cancel_flag` would pass every test.

5. `src/ui/app/tests/redis.rs:224` — the comment says a key whose kind was never filed falls back to `TYPE`; the test checks only the filed `hash` case. `open_key_tab` (`panels.rs:119`) with no `key_kinds` entry (e.g. after a reconnect cleared them) is unexercised. Add an `OpenKey` for an unscanned key and assert the `TYPE` script, or drop the claim from the comment.

6. `src/ui/app.rs:474-490, 563` — reconnect state reset for Redis (`link.keys.reset()`, `key_kinds.remove`, `connect_error.remove`) and `ScanFailed` routing to the key tree are untested. A stale `connect_error` line staying under a profile after a later successful connect would go unnoticed. Low priority. One test (bad index → fix profile → connect → error line gone) covers the most visible case.

## Tests checked, no finding
- `a_redis_profile_opens_on_a_redis_thread_with_its_settings`, `a_bad_database_index_is_said_in_the_tree`: AC 1, both catch real routing/validation bugs.
- `a_redis_run_goes_to_the_redis_thread_and_into_the_log`: run routing + history under the Redis `DbKey` (AC 2, AC 5).
- `a_redis_write_on_a_read_only_connection_asks_before_the_override`, `a_redis_write_on_a_confirming_database_asks`, `run_gate.rs` `kv_*` unit tests: gate wiring and line-by-line classification, including an unparsable line counting as a write.
- `the_key_tree_lists_keys_and_a_click_opens_one_with_its_command`: scan → tree → `OpenKey` → `HGETALL` (AC 3).
- AI panel part of `explain_the_ai_and_the_search_are_off_for_a_redis_tab`: valid.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
