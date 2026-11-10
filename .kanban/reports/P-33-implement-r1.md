# P-33 — implement r1

## Stopped: the two named live tests ask for something SQL Server does not send

`Plans::Actual` is correct in `src/db/worker.rs`. The missing `Event::Plan` is not caused by the
`SET STATISTICS XML ON` batch, the order of request and run, how the run is sent, or `is_plan_set`:
**SQL Server generates no plan at all for a bare constant `SELECT` (no `FROM`, no `WHERE`, no
`OPTION`), so `SET STATISTICS XML ON` has no plan to report for it.** Both failing tests use exactly
that SQL.

| test | SQL | server sends |
| --- | --- | --- |
| `an_actual_plan_streams_its_rows_and_adds_one_plan` (passes) | `SELECT TOP 5 name FROM sys.objects` | showplan set after the rows |
| `an_actual_plan_numbers_only_its_result_sets_and_plans_every_statement` (fails) | `SELECT 1 AS a; SELECT 2 AS b` | nothing — no plan exists |
| `a_plan_with_a_failing_batch_still_turns_its_request_off`, `actual: true` (fails) | first batch `SELECT 1 AS one` | nothing — no plan exists |
| same test, `actual: false` (passes) | same SQL | `SHOWPLAN_XML` compiles it, so a plan does exist |

Evidence (worker not in the path):

- raw tiberius against 127.0.0.1:14330 — `SET STATISTICS XML ON` batch, then the run batch:
  - `SELECT 1 AS a; SELECT 2 AS b` → `meta a`, `row`, `meta b`, `row`. No showplan set, so nothing
    can reach `is_plan_set`.
  - `SELECT 1 AS a WHERE 1 = 1; SELECT 2 AS b WHERE 2 = 2` → `meta a`, `row`, **`meta "Microsoft SQL
    Server 2005 XML Showplan"`**, `row`, `meta b`, `row`, **showplan**, `row`. Two plans, one per
    statement, interleaved — the worker's numbering and collection handle this correctly.
  - same through `client.query` (RPC) instead of `simple_query`: identical.
  - `SET STATISTICS XML ON; SELECT 1 AS a` in one batch: identical (no plan).
- `sqlcmd` inside the test container, independent client: `SET STATISTICS XML ON` +
  `SELECT 1 AS a; SELECT 2 AS b` prints only the two result sets.
- `sys.dm_exec_query_stats` × `sys.dm_exec_text_query_plan`: no plan for the batch
  `SELECT 1 AS a; SELECT 2 AS b`; a plan for `SELECT 1 AS a WHERE 1 = 1`.
- statements that do get an actual plan: any `FROM`, a `WHERE`, `ORDER BY`, `OPTION (RECOMPILE)`,
  `FOR BROWSE`. Not enough: `SET FORCEPLAN ON`, `SET NO_BROWSETABLE ON`, `SET STATISTICS PROFILE ON`,
  `BEGIN … END`, `EXEC('…')`, `sp_executesql`, a backstop transaction.

## Changed

- `tests/live.rs` (+63, no existing test touched): two live tests that pin the behaviour the card is
  really about, on SQL the server plans —
  - `an_actual_plan_numbers_only_its_result_sets_and_plans_every_planned_statement` — plan sets cost
    the grid neither a `set_index` nor a row, both plans come back (`started(0) rows(0) started(1)
    rows(1) plan done`, `total_rows: 2`, 2 documents).
  - `an_actual_plan_with_a_failing_batch_sends_the_plan_it_already_has` — an actual plan whose second
    batch fails still sends the plan of the first and turns `STATISTICS XML` off (`… plan failed`,
    then a plain run without a plan).
- `src/db/worker.rs`: unchanged — no defect found in the actual path.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' cargo test -q --test live -- --ignored
```

- fmt/clippy clean; unit tests 481 passed, 0 failed.
- live: **41 passed, 4 failed** — not green.
  - `an_actual_plan_numbers_only_its_result_sets_and_plans_every_statement`,
    `a_plan_with_a_failing_batch_still_turns_its_request_off` (actual branch): as above, the server
    reports no plan for the SQL these tests send.
  - `a_table_and_a_view_answer_the_source_of_the_object_that_was_asked_for`,
    `an_object_that_is_not_there_fails_the_definition_it_was_asked_for`: P-32 (`sys.indexes.name` /
    GROUP BY in `src/db/catalog.rs`), already red on this branch before my change, outside P-33's
    boundary.

Committed on this branch: `2965584 P-33: live tests for actual plans on statements the server really plans`.

## Left open — needs the overseer

1. The two P-33 tests cannot pass as written without changing them, which the brief forbids.
   Cheapest honest fix: give their statements a plan, e.g. `SELECT 1 AS a WHERE 1 = 1; SELECT 2 AS b
   WHERE 2 = 2` and `SELECT 1 AS one WHERE 1 = 1` — the assertions then hold unchanged. My two added
   tests are that fix in test form and pass against the untouched worker.
2. Alternative, not done: run the script twice for `Plans::Actual` (estimated pass for the plans,
   real pass for the rows). That would satisfy both tests but shows the user estimated plans labelled
   as actual and doubles the round trips; it also cuts against "keep the estimated path and the
   protocol unchanged".
3. Acceptance criterion "the full live suite is green" additionally needs P-32's definition fix.

Reason for stopping: the card's acceptance criteria name two live tests whose expectation this SQL
Server cannot satisfy; fixing them means editing those tests, which the brief puts out of bounds.

KANBAN-BLOCKED P-33
