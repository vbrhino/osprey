# P-33 — implement r3

Rework round 2, test-coverage findings 1, 2 and 4 (finding 3 falls with 1).

## Changed

- `tests/live.rs` — the two named tests now read real objects, so the server really plans them:
  - `an_actual_plan_numbers_only_its_result_sets_and_plans_every_statement`:
    `SELECT TOP 1 name FROM sys.objects; SELECT TOP 1 name FROM sys.columns`
    (two different statements, so a plan-per-batch bug cannot pass on a duplicate).
    Comment naming the cause: `// Over real tables: the server plans no constant SELECT, so it reports no actual plan for one.`
  - `a_plan_with_a_failing_batch_still_turns_its_request_off`: first batch
    `SELECT TOP 1 name FROM sys.objects` (second batch still `SELECT * FROM dbo.no_such_table`), for
    `actual = true` and `false`. Comment: `// Over a real table: a constant SELECT is never planned, so it reports no actual plan.`
  - Assertions unchanged in both: `started(0) rows(0) started(1) rows(1) plan done`, `chunks [(0,1),(1,1)]`,
    `total_rows: 2`, 2 plan documents; and `started(0) rows(0) plan failed` + 1 plan document + the
    following plain run comes back without a plan.
- `src/db/worker.rs` — doc comment on `STATISTICS_XML_ON` reworded to what the probes showed: a SELECT
  over no object is never planned, so it reports no plan. Still no behaviour change; estimated path,
  protocol and the always-off of the plan request untouched.
- No new tests, no test deleted or weakened. A temporary probe test used to find the cause was removed
  before committing (the live suite is back to 43 tests).

## Why `WHERE 1 = 1` (r2) was not enough

Probed on 14330 through the worker's own path (`simple_query`, same as the server sees from sqlcmd):

| statement | actual plan |
| --- | --- |
| `SELECT 1 AS a; SELECT 2 AS b` | never — no plan exists |
| `SELECT 1 AS a WHERE 1 = 1` (×2) | **unreliable**: green in one full-suite run, red in the next |
| `SELECT TOP 1 name FROM sys.objects` (×2, different tables) | always — 2 plan documents |

`DBCC FREEPROCCACHE` does not explain it: the constant form failed after a warm cache and passed right
after the cache was freed. A constant SELECT is the case the optimiser may not plan at all, so it is a
bad fixture; a statement over a real object is planned every time. That is the cause named in the
comments.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' cargo test -q --test live -- --ignored
```

- fmt/clippy: clean, no warnings, no `#[allow(..)]`.
- unit/doc tests: 494 passed, 0 failed, 4 ignored.
- live: **43 passed, 0 failed** — repeated 5× in parallel, 2× with `--test-threads=1` (the reviewer's
  mode), and once straight after `DBCC FREEPROCCACHE` (cold plan cache). All green, including both
  acceptance-criteria tests and both `actual` iterations of the failing-batch test.

## Commits on `kanban/P-33`

- `5848c22` P-33: plan tests read a real table, the server plans no constant SELECT
- `bfd4095` P-33: give the two plan tests statements the server really plans
- `e1995a4` P-33: carry build (P-32 definition fix) so the live suite runs green

Not pushed.

## Left open

- Nothing in P-33's scope. For the record: `Plans::Actual` cannot show a plan for a statement SQL Server
  does not plan (a SELECT over no object). If the UI should still answer something for such a script,
  that is a product decision, not a worker fix.
- The live plan tests depend on the server's own planning; if a future fixture again uses a statement
  the optimiser may skip, the same intermittent red comes back. The comments in both tests say so.

KANBAN-DONE P-33
