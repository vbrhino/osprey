# P-06 — implement r2

Branch `kanban/P-06`, commit `a28b50e` on top of r1 `c3bd28b`.

## Findings fixed

### architecture 1 — the ungated estimated path could be made to run (blocking)

`SET SHOWPLAN_XML OFF GO KILL 53` on a read-only connection: batch 1 is a `SET`, which the server
executes even under `SHOWPLAN_XML ON`, so batch 2 really ran — with `check_read_only` skipped because
"nothing executes". Fixed fail-closed, before a byte is sent:

- `check_estimated_script(sql) -> Result<(), Refused>` in `src/db/worker.rs`: refuses a script with
  any word starting with `SHOWPLAN` (`SHOWPLAN_XML` / `_ALL` / `_TEXT`, any case, bracketed or
  double-quoted too), and refuses a script that does not tokenize, as the gate does. Message keeps the
  gate's prefix: `read-only connection: an estimated plan may not change SHOWPLAN_XML`.
- `query()` now picks the check by what the command does: `guarded && plans.runs()` → `check_read_only`,
  `guarded && !plans.runs()` → `check_estimated_script`. A write script still plans fine on a read-only
  connection — that is the point of the criterion; only a script that switches the plan request off is
  refused.
- Unit test `an_estimated_script_that_changes_showplan_is_refused` (the review asked for one on this
  check; it is a private function in `worker.rs`, so the test reaches it directly — the behaviour it
  guards cannot be reached without a server).
- Live test `an_estimated_plan_that_changes_showplan_on_a_read_only_connection_is_refused`: the script
  above → `QueryFailed` with the gate's words, and afterwards `OBJECT_ID('tempdb..#planned')` is NULL.

### architecture 2 — `is_plan_set` applied to plain `Execute` too

`run_batch` now takes `plans` and collects a `Microsoft SQL Server 2005 XML Showplan` set only when
`plans.collects()` (Estimated or Actual). A plain `Execute` whose own script sets `STATISTICS XML ON`
streams those sets as result sets again — no silent change to an existing command, and P-21 only ever
sees `Plan` for an `Explain`.

### architecture 3 — no `Plan` event when the script reports no plan rows

Kept as intended and now said in the code: the comment above the `Plan` send in `execute()` states that
a script of only `DECLARE`/`SET` batches sends no `Plan`, only its end event. **For P-21:** the plan
pane must not wait for a `Plan` that never comes.

### test-coverage 1 — the backstop of the estimated path was not tested

The suggested witness (`SET SHOWPLAN_XML OFF GO SELECT … INTO #planned` → the write must not land) is
now the refusal test above: nothing is sent at all, which is stronger than a rollback. The trancount
probe in `an_estimated_plan_on_a_read_only_connection_is_not_refused_and_writes_nothing` is kept — it
catches a transaction left open (e.g. a rollback sent while the server was still planning) — and its
comment and failure message now say what it proves. That path cannot be witnessed any further: with
showplan on nothing executes, so a missing `BEGIN TRANSACTION` leaves nothing observable.

### test-coverage 2 — only single-statement scripts were tested

Two new live tests:

- `an_estimated_plan_comes_as_one_document_per_batch` — `SELECT 1 GO SELECT 2` → 2 XML documents
  (catches `xml` being started over per batch).
- `an_actual_plan_numbers_only_its_result_sets_and_plans_every_statement` — `SELECT 1 AS a; SELECT 2 AS b`
  → `started(0) rows(0) started(1) rows(1) plan done`, `chunks == [(0,1),(1,1)]`, `total_rows: 2`,
  2 XML documents (catches a plan set consuming a `set_index`).

### test-coverage 3 — the OFF-after-failure path for actual plans

`a_plan_with_a_failing_batch_still_turns_its_request_off` now loops `actual in [false, true]`, with the
expected sequence per mode (`started(0) rows(0) plan failed` for an actual plan), then asserts a
following `SELECT 1` streams rows without a plan.

### test-coverage 4 — `SET SHOWPLAN_XML ON` failing is untestable

Named instead of left silent: no test covers "if `SET SHOWPLAN_XML ON` fails, nothing else is sent and
the result is `QueryFailed`" (`src/db/worker.rs`, the `asked` branch). The live server gives no way to
make that `SET` fail from a session. It is fail-closed: `failed` is set, the batch loop is skipped, the
`OFF` is not sent (it was never on) and the rollback still runs. **Suggested card note:** verified by
reading only.

### code-guidelines (accept, minors taken)

- `Ended` doc: "How a query ended …" (was `Execute`).
- The read-only estimated test's `@@TRANCOUNT` failure message no longer reads backwards.
- The two `query(...)` calls in the `Execute`/`Explain` arms are left as they are: the arms differ in
  how they compute `guarded`/`plans`, and merging them would need a match on the command inside.

## Files

- `src/db/worker.rs` — `check_estimated_script`, `unquoted`, `SHOWPLAN_WORD`; `query()` picks the
  check; `Plans::collects()`; `run_batch` takes `plans`; `Ended` doc; one unit test.
- `tests/live.rs` — 3 new live tests, the failing-batch test for both modes, comment/message fixes.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy no findings; unit `307 passed; 0 failed; 3 ignored`; live suite compiles, `39 ignored`
(not run — the brief forbids it; nothing touched port 1433); doc tests and examples pass.

## Left open

- The 9 plan live tests are **unrun** by me. Assumptions the overseer's run settles: the actual plan's
  XML set follows its statement's rows; `SET SHOWPLAN_XML ON` is accepted inside the backstop
  transaction; `SELECT * FROM dbo.no_such_table` fails under showplan (compile-time name resolution).
- Residual on the guarded estimated path, for the overseer to judge: under `SHOWPLAN_XML ON` only
  `SET`/`DECLARE` statements execute, and the gate's option list (`NOCOUNT`, `LOCK_TIMEOUT`, …) is
  harmless — but a `SET` the gate refuses, e.g. `SET TRANSACTION ISOLATION LEVEL SERIALIZABLE` or
  `SET IDENTITY_INSERT`, still runs there. No statement executes and no write happens; it is a session
  state leak the backstop does not undo. Closing it means re-checking the `SET` options of the script
  on this path, which duplicates the gate's list.
- `Plan` for a query that failed carries the plans of the batches that came back; a query with no plan
  rows sends no `Plan` at all. Both need to be known by P-21.
- `Command::Definition` and `LoadCatalog` are still placeholders (P-08).

KANBAN-DONE P-06
