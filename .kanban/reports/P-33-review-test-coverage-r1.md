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

VERDICT: rework
KANBAN-DONE P-33
