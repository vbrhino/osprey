# P-06 — Worker: estimated and actual execution plans

You implement card P-06 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/P-06-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Implement `Command::Explain` in `src/db/worker.rs` as the criteria say.

## Constraints
- Reuse the execute path for actual plans (a flag into the existing batch runner), not a copy of it.
Live tests (`tests/live.rs`, `#[ignore]`) read `MSSQL_TEST_HOST`, `MSSQL_TEST_PORT`, `MSSQL_TEST_PASSWORD`
(user `sa`), like the existing ones. You may not run them; the overseer does.

## Boundaries
`src/db/worker.rs`, `tests/live.rs`.

## Acceptance criteria
- [ ] estimated (`actual: false`): `SET SHOWPLAN_XML ON` alone, then each batch, collecting the single XML cell of each result, then `SET SHOWPLAN_XML OFF` on every path (also after a failing batch); `Plan { xml }` then `QueryDone { total_rows: 0 }`
- [ ] if `SET SHOWPLAN_XML ON` fails, nothing else is sent and the result is `QueryFailed`
- [ ] estimated on a read-only connection: no gate (nothing executes), but inside the backstop transaction
- [ ] actual (`actual: true`): gate and backstop as for `Execute`; `SET STATISTICS XML ON` before, `OFF` after on every path; result sets stream as usual except a set whose only column is `Microsoft SQL Server 2005 XML Showplan`, which is collected into `Plan` instead
- [ ] the cancel flag works for `Explain` as for `Execute`
- [ ] live: estimated plan of `SELECT * FROM sys.objects` is one XML containing `<ShowPlanXML`; actual plan of `SELECT TOP 5 name FROM sys.objects` returns 5 rows and one plan; after either, `SELECT 1` returns rows normally (showplan is off again)

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.
- Never put a real hostname, user or password in code or tests: use `example.test`, `sa`, `secret`.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).
Never connect to a server on port 1433: on this machine it is a tunnel to a client's server.


## Rework round 2: fix these review findings (your code is on this branch)

### architecture
# P-06 review — architecture (r1)

Scope check: `git diff build...HEAD` touches only `src/db/worker.rs` and `tests/live.rs`, as assigned. No
public signature changed (`Command::Explain`, `Event::Plan`, `WorkerHandle`, `spawn` as in
`architecture.md`). Channels stay `std::sync::mpsc`; the only shared state is still the cancel
`AtomicBool`, cleared at the start of `Explain` as of `Execute`. `cargo fmt --check` and
`cargo clippy --all-targets -D warnings` clean.

## Findings

1. `src/db/worker.rs:221-247` + `:255-264` (`Explain { actual: false }` on a read-only connection skips
   `check_read_only`) — a script can switch the plan request off itself and then run ungated:
   ```
   SET SHOWPLAN_XML OFF
   GO
   KILL 53            -- or DBCC …, EXEC xp_cmdshell …, SHUTDOWN, sequence/identity burns
   ```
   Batch 1 is a `SET`, which the server executes even under `SHOWPLAN_XML ON`; batch 2 then really runs.
   The backstop transaction only undoes transactional writes. The premise "nothing executes, so no gate"
   (architecture.md §Execution plans) does not hold for a script that turns showplan off, so the
   read-only guarantee ("enforced on the DB thread, every path") breaks on the estimated path. Why it
   matters: read-only is the app's core safety contract (default on for new profiles). Minimal fix,
   fail-closed like the gate: on a guarded estimated plan, refuse a script in which any batch sets
   `SHOWPLAN_XML`/`SHOWPLAN_ALL`/`SHOWPLAN_TEXT` (or simply any `SHOWPLAN` token) with
   `QueryFailed { "read-only connection: …" }` before anything is sent; plus one unit test on that
   check and one live test. The overseer may prefer to amend architecture.md instead; either way it
   needs a decision, not silence.

2. `src/db/worker.rs:716` / `:780` (`is_plan_set` applies to every query, also `Plans::None`) — a plain
   `Execute` whose script itself sets `STATISTICS XML ON` now gets those sets as `Event::Plan` instead of
   grid sets. The card scopes the rule to `actual: true`; for `Execute` it is a silent behaviour change
   of an existing command. Low impact (`ui/session.rs:111` ignores `Plan`, so those sets vanish from the
   grid until P-21 routes them). Either gate it on `plans` being `Actual`, or record the rule in
   architecture.md so P-21 knows `Plan` may arrive for an `Execute`.

3. `src/db/worker.rs:636-641` — an estimated plan whose script yields no plan rows (e.g. only
   `DECLARE`/`SET` batches) sends no `Plan`, only `QueryDone`. The criterion says `Plan { xml }` then
   `QueryDone`. Fine if intended; then say so in the docstring of `Event::Plan` consumers (P-21), since the
   plan pane must not wait for a `Plan` that never comes. Not blocking.

No over-engineering finding: `Uplink` and `Plans` are private, keep `execute`/`run_batch` under clippy's
argument limit, and replace three threaded parameters; the `query` extraction removes the duplication
`Explain` would otherwise have copied from `Execute`.





### test-coverage
# P-06 review — test coverage, round 1

Scope: `git diff build...HEAD` (`src/db/worker.rs`, `tests/live.rs`). Unit suite green per `P-06-verify.log`; the six new live tests are `#[ignore]` and **unrun** (no `MSSQL_TEST_*` here either), so every live assumption below is unverified.

## Findings

- `tests/live.rs:1280` (`an_estimated_plan_on_a_read_only_connection_is_not_refused_and_writes_nothing`): the AC's "inside the backstop transaction" is not tested. The test passes even when the estimated plan runs with `guarded = false` and no `BEGIN TRANSACTION`: under SHOWPLAN the `SELECT INTO #planned` never runs, so `#planned` is absent anyway, and `@@TRANCOUNT = 1` comes from the follow-up `run_query`'s own backstop. The backstop matters here because the estimated path skips the gate, and a user script can turn showplan off itself. Fix: on `read_only_worker`, plan `SET SHOWPLAN_XML OFF\nGO\nSELECT 1 AS x INTO #planned` (estimated), then assert `OBJECT_ID('tempdb..#planned')` is NULL. Without the backstop the write lands. Keep the trancount check, which does catch a ROLLBACK sent before SHOWPLAN OFF.
- `tests/live.rs:1247` / `:1310`: only single-statement scripts are tested, so the "each batch, collecting … each result" part of the AC has no test. Two plausible bugs pass every test: `xml` reset per batch (only the last plan survives), and a plan set using up a `set_index` (with STATISTICS XML the plan set follows each statement's rows, so a second statement would be announced as `started(2)`). Fix: an estimated plan of `SELECT 1\nGO\nSELECT 2` asserting 2 XML documents, and an actual plan of `SELECT 1 AS a; SELECT 2 AS b` asserting `started(0)`, `started(1)`, 2 XML documents and `total_rows: 2`.
- `tests/live.rs:1369` (`a_plan_with_a_failing_batch_still_turns_its_request_off`): runs only `actual: false`. The AC also says "`STATISTICS XML OFF` after on every path" for actual plans, and no test covers the failure path there. A regression that ties OFF-after-failure to the estimated request would pass. Fix: run the same test for `actual: true` too (a loop over both, or a second test): `SELECT 1 AS one\nGO\nSELECT * FROM dbo.no_such_table`, then `SELECT 1` streams without a plan.
- `src/db/worker.rs:565` (the `SHOWPLAN_XML ON` failure branch): no test covers the AC "if `SET SHOWPLAN_XML ON` fails, nothing else is sent and the result is `QueryFailed`". The live server can't easily be made to fail it. It is fail-closed safety on an ungated path, so name the gap in the card rather than leaving it silently unverified. Not blocking.

## Covered adequately
- Estimated `Plan` then `QueryDone { total_rows: 0 }`, `<ShowPlanXML`, no `ResultStarted`, SHOWPLAN off afterwards: `:1247`.
- Actual: 5 rows streamed, one plan, plan rows not counted, STATISTICS off afterwards: `:1310`.
- Actual on a read-only connection: gate refuses, nothing runs: `:1342`.
- Cancel of an actual plan: `:1396`. The stale-flag clear is shared through `query()` and covered by `a_stale_cancel_flag_does_not_stop_the_next_query`.
- `Explain` without a connection answers its own `query_id` (catches a fall-through to the old placeholder): `worker.rs:900`.



