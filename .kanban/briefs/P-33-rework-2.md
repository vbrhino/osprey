# P-33 — Fix: Actual Explain returns no plan

You implement card P-33 of the board in `.kanban/`. Read `.kanban/architecture.md` (Explain section) and the
card `.kanban/*/P-33-*.md`. Nothing else on the board concerns you.

## Goal
With `Plans::Actual` the worker runs the script and streams its result sets, but no `Event::Plan` comes
back. Live result for `SELECT 1 AS a; SELECT 2 AS b`: `started(0) rows(0) started(1) rows(1) done`;
expected `… rows(1) plan done`. No third set is announced either, so the plan set is not misread as a
result set: it never reaches `is_plan_set`. Find why (the `STATISTICS XML ON` batch, the order of the
request and the run, how the run is sent, or how `is_plan_set` matches the column) and fix it.
Write a one-line comment at the fix naming the cause.

## Constraints
- Keep the estimated path and the protocol unchanged.
- The plan request is always turned off again, also when a batch fails.

## Pointers
- `src/db/worker.rs`: `Plans`, `STATISTICS_XML_ON/OFF`, `is_plan_set`, the streaming loop.
- `tests/live.rs`: `an_actual_plan_numbers_only_…`, `a_plan_with_a_failing_batch_…`.

## Boundaries
Only `src/db/worker.rs` (and `tests/live.rs` only to add a test, never to change the two above).

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every test catches a plausible bug: name it in a one-line comment above the test. Do not delete or weaken
  an existing test; the failing live tests are the specification.
- Small targeted edits; commit after each step so a timeout keeps the progress.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' cargo test -q --test live -- --ignored
```
All green. The live suite runs against the local container on 127.0.0.1:14330. Never connect to a server on
port 1433: on this machine it is a tunnel to a client's server.
Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).

## Decision (overseer, 2026-11-10): your code is on branch `kanban/P-33`

Your diagnosis holds: the server sends no actual plan for a constant `SELECT 1` (verified on 14330). Take your
option 1. You may change only the SQL of the two named live tests so their statements get a plan
(`SELECT 1 AS a WHERE 1 = 1; SELECT 2 AS b WHERE 2 = 2`, `SELECT 1 AS one WHERE 1 = 1`), with a one-line
comment saying why; their assertions stay as they are. Remove any of your added tests that then test the same
thing twice. `build` now carries P-32, so the full live suite must be green.


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
# P-33 review — test-coverage (r1)

Ran: `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' cargo test -q --test live -- --ignored --test-threads=1`
Result: 41 passed, 2 failed — exactly the two tests the card names.

## Findings

1. tests/live.rs:1515 — `an_actual_plan_numbers_only_its_result_sets_and_plans_every_statement` FAILS (AC 1).
   `SELECT 1 AS a WHERE 1 = 1; SELECT 2 AS b WHERE 2 = 2` still yields no plan: the server folds the constant
   predicate, so it plans nothing. Got `[started(0), rows(0), started(1), rows(1), done]`, wanted `... plan, done`.
   The fixture does not give the statements a plan; the card is not delivered. Use statements over a real
   object (e.g. `SELECT TOP 1 name FROM sys.objects; SELECT TOP 1 name FROM sys.objects`), as the passing
   `an_actual_plan_streams_its_rows_and_adds_one_plan` does.

2. tests/live.rs:1581 — `a_plan_with_a_failing_batch_still_turns_its_request_off` FAILS for `actual = true` (AC 2).
   `SELECT 1 AS one WHERE 1 = 1\nGO\n...` again gets no plan: got `[started(0), rows(0), failed]`, wanted
   `[started(0), rows(0), plan, failed]`. Same cause, same fix (a statement over a real table). The `false` case
   passed in this run only up to the failing `true` iteration; re-verify both after the fix.

3. src/db/worker.rs:39 — the only production change is a doc comment. The card says "no Plan event arrives" for
   `Plans::Actual`; no code or test shows that was an actual worker defect rather than a fixture issue. If
   constants-only statements are the sole cause, the comment is fine, but then nothing guards a worker regression
   for the multi-statement case until finding 1 is fixed (the multi-statement and failing-batch paths have no
   passing test today).

4. AC 3 (full live suite green) is not met: 2 of 43 fail.



