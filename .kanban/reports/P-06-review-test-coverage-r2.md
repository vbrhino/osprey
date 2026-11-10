# P-06 review — test coverage, round 2

Scope: r1 findings against `a28b50e`. Unit suite: `307 passed; 0 failed; 3 ignored`. Live tests are still unrun here (no `MSSQL_TEST_*`).

## r1 findings

- **1. Estimated backstop untested** — resolved by a different fix. A script that changes SHOWPLAN is now refused by `check_estimated_script` (`worker.rs:354`). The live test `an_estimated_plan_that_changes_showplan_on_a_read_only_connection_is_refused` fails if the estimated path runs with `guarded = false`, because `refused` is then `None` and the script plans and writes. The unit test `an_estimated_script_that_changes_showplan_is_refused` covers the refusal and the one bypass it closes (`SET SHOWPLAN_XML OFF GO KILL 53`), plus the tokenize-error path. A missing `BEGIN TRANSACTION` alone stays unobservable while showplan is on. That is acceptable: the code is shared with `Execute`, whose backstop tests catch it. The trancount probe still catches a ROLLBACK sent before OFF. Fixed.
- **2. Multi-statement plans** — `an_estimated_plan_comes_as_one_document_per_batch` (2 XML) catches `xml` being started over per batch. `an_actual_plan_numbers_only_its_result_sets_and_plans_every_statement` catches a plan set using up a `set_index` (`started(1)`), a plan lost per statement (2 XML) and plan rows counted (`total_rows: 2`). Fixed.
- **3. Actual plan with a failing batch** — `a_plan_with_a_failing_batch_still_turns_its_request_off` now loops over `actual in [false, true]`, with the expected sequence for each and a `SELECT 1` follow-up for each. Fixed.
- **4. `SET SHOWPLAN_XML ON` failure** — named as untestable in `P-06-implement-r2.md`, with a card note. Non-blocking, as in r1.

## New since r1

- `worker.rs:755` (`plans.collects()`): no test fails if a plain `Execute` starts collecting showplan sets again. This restores the `Execute` behaviour from before P-06 rather than adding new behaviour, so it is not blocking. A cheap witness would be `Execute` of `SET STATISTICS XML ON\nGO\nSELECT 1\nGO\nSET STATISTICS XML OFF`, expecting a `started(1)` set and no `Plan`.

VERDICT: accept
KANBAN-DONE P-06
