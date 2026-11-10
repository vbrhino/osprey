# Review brief P-33 — facet: test-coverage

You review ONE facet of card P-33. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want Explain (actual) to show the plan of the statements that ran, so that I can see where the time went.

## Scope

- `src/db/worker.rs`: the `Plans::Actual` path (`SET STATISTICS XML ON` … `OFF`). The run streams its result sets and ends `done`, but no `Plan` event arrives; the estimated path works.

## Out of scope

- the estimated path, the plan parser, the UI

## Acceptance criteria

- [ ] live `an_actual_plan_numbers_only_its_result_sets_and_plans_every_statement` passes
- [ ] live `a_plan_with_a_failing_batch_still_turns_its_request_off` passes for `actual = true` and `false`
- [ ] the full live suite on 127.0.0.1:14330 is green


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

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
