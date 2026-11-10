# N-08 review — test-coverage, round 1

Scope: `git diff build...HEAD` (`src/db/worker.rs`, `tests/live.rs`). None of the 10 new live tests has run: no server was available to the implementer or here (`N-08-implement-r1.md`).

## Findings

1. `tests/live.rs:355-361` — **the test is wrong and will fail live.** Every `Execute` on a read-only connection opens `BEGIN TRANSACTION` first (`src/db/worker.rs:331`). The third query, `SELECT @@TRANCOUNT`, therefore returns `1`, not `0`, even when the rollback is correct.
   - Why it matters: once a server runs the test, it fails against correct code. As written, it cannot show whether the rollback ran.
   - Fix: assert `1` on both `@@TRANCOUNT` queries. If the previous rollback is missing, the second one returns `2`, so the test catches a missing rollback.

2. `tests/live.rs` (missing test) — **no test covers the rollback after a failed batch.** The criterion says the rollback also runs "after a failed batch" (`worker.rs:356-363`, after the `break`). If a refactor puts back the early `return QueryFailed` from the old loop, the transaction stays open and nothing catches it.
   - Why it matters: an open transaction holds locks, and every later read-only query nests one level deeper inside it.
   - Fix (live): on a read-only worker, run a script the gate allows that fails, e.g. `SELECT CAST('x' AS int)` or the `RAISERROR` the existing live test uses. Assert `QueryFailed`. Then assert `SELECT @@TRANCOUNT` returns `1`, not `2`.

3. `tests/live.rs:384-388` — **the second half of `a_read_only_connection_refuses_a_write_before_sending_it` catches no bug.** If the gate let `SELECT … INTO #written` through, the backstop rollback would drop `#written` anyway, so `Invalid object name` shows up either way.
   - Why it matters: this assertion claims to prove "nothing was sent". Only the first two assertions catch a broken gate (sequence `["failed"]` and the `read-only connection:` text).
   - Fix: drop the second half, or give it a witness the rollback cannot undo. An identity value consumed or a sequence value used would still change after a rollback.

4. `src/db/worker.rs:224` (missing test) — **no worker-level test checks that `UseDatabase` quotes the name.** `quote_ident` has its own test in `catalog.rs:223`, but a regression to `format!("USE {database}")` passes every test here: `tempdb` and `NoSuchDatabaseHere` need no quoting.
   - Why it matters: `UseDatabase` puts a name the UI supplies straight into SQL.
   - Fix (live): send `UseDatabase("tempdb]; SELECT 1 --")`. Assert `UseFailed` with that exact name, and that `DB_NAME()` is unchanged afterwards.

5. `tests/live.rs:479` — **`use_database_reports_a_database_it_cannot_open` hard-codes `master`.** That value comes from `live_server()` setting no database (`..ConnConfig::default()`), which the test does not state.
   - Why it matters: the test is weak rather than wrong. If `USE` partly succeeded and left the connection in `master`, the test would pass anyway.
   - Fix: read `DB_NAME()` before the failed `USE` and assert it is the same afterwards.

Not a finding: a failing `ROLLBACK` and a failing `BEGIN` → `QueryFailed` have no test. No script the gate allows can force either to fail live, and the worker has no seam for faking the client. The implementer recorded this gap.

VERDICT: rework

KANBAN-DONE N-08
