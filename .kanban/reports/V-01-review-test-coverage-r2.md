# V-01 review — test-coverage, round 2

Scope: `git diff build...HEAD`. This round adds only `345c6dc`, which changes `tests/live.rs` and touches no production code.

Checks run:
- `cargo fmt --check`: green.
- `cargo clippy --all-targets -D warnings`: green.
- `cargo test -q`: green.
- Full live suite against 127.0.0.1:14330: 104 of 104 passed.

## Round-1 findings, rechecked against the new tests

I reasoned out which plausible bug each new test would catch; I did not mutate the code.

| Finding | Test | Plausible bug it catches |
|---|---|---|
| Exactly the allowance | `a_result_of_exactly_the_allowance_ends_without_a_pause` | Pausing after the last allowed row: `TOP 1000` then ends on `Paused` instead of `QueryDone`, and the test fails. |
| Counting across sets and batches | `the_allowance_counts_the_rows_of_every_set_and_batch_of_the_run` | A counter per set or per batch: the run never pauses, so `collect_until_paused` hits `QueryDone` and the test fails. The chunks `(0,400) (1,400) (2,200)` also pin the flush before the pause and the set numbers across `GO`. |
| Plan rows | `the_plan_of_an_actual_run_does_not_count_against_the_allowance` | Counting or checking the plan XML row: at `rows == allowance` the plan row pauses the run, so the sequence or `total_rows: 5` fails. |

## Findings

None.

VERDICT: accept
KANBAN-DONE V-01
