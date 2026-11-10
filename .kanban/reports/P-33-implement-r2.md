# P-33 — implement r2

Per the overseer decision (2026-11-10): option 1. The two named live tests now send statements the
server really plans; their assertions are unchanged. `src/db/worker.rs` keeps no logic change.

## Changed

- `tests/live.rs`
  - `an_actual_plan_numbers_only_its_result_sets_and_plans_every_statement`: SQL is now
    `SELECT 1 AS a WHERE 1 = 1; SELECT 2 AS b WHERE 2 = 2`, with the one-line comment
    `// WHERE gives the statement a plan: the server plans no bare constant SELECT.`
    Assertions as they were: `started(0) rows(0) started(1) rows(1) plan done`, `chunks [(0,1),(1,1)]`,
    `total_rows: 2`, 2 plan documents.
  - `a_plan_with_a_failing_batch_still_turns_its_request_off`: first batch is now
    `SELECT 1 AS one WHERE 1 = 1` (same comment above the `run_plan` call), for `actual = true` and
    `false`. Assertions as they were.
  - Removed my two r1 tests
    (`an_actual_plan_numbers_only_its_result_sets_and_plans_every_planned_statement`,
    `an_actual_plan_with_a_failing_batch_sends_the_plan_it_already_has`): with the SQL fixed they test
    the same thing as the two named tests.
- `src/db/worker.rs`: doc comment on `STATISTICS_XML_ON` only — names the cause: a statement the server
  does not plan at all (a bare constant SELECT) reports no plan for it. No behaviour change; the
  estimated path and the protocol are untouched, and the plan request is still turned off after every
  run, including a failed batch.
- Branch: merged `build` into `kanban/P-33` (`e1995a4`) so the branch carries P-32's definition fix;
  without it two live tests outside P-33's boundary stay red.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' cargo test -q --test live -- --ignored
```

- fmt/clippy: clean, no warnings, no `#[allow(..)]`.
- unit/doc tests: 494 passed, 0 failed, 4 ignored; live binary 43 ignored; 2 passed.
- live (127.0.0.1:14330): **43 passed, 0 failed** — the full live suite is green, including both
  acceptance-criteria tests.

## Commits on `kanban/P-33`

- `2965584` P-33: live tests for actual plans on statements the server really plans (r1, now reduced)
- `e1995a4` P-33: carry build (P-32 definition fix) so the live suite runs green
- `bfd4095` P-33: give the two plan tests statements the server really plans

Not pushed.

## Left open

- Nothing in P-33's scope. For the record: `Plans::Actual` cannot produce a plan for SQL Server does not
  plan (bare constant SELECT, no FROM/WHERE/OPTION). If the UI should still show something for such a
  statement, that is a product decision for the overseer, not a worker fix — the alternative of running
  the script twice (estimated pass for plans, real pass for rows) would label estimated plans as actual
  and double the round trips.
- r1's two added tests are gone, so the plan-set-numbering coverage now lives in the named test itself.

KANBAN-DONE P-33
