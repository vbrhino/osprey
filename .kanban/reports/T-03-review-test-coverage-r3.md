# T-03 review — test-coverage (round 3)

Run: `cargo test --test uat` 3 pass, 11 ignored; `cargo test --example uat_report` 4 pass.

Round 2 findings:
- `Drop for Uat` untested — fixed: `a_scenario_logs_its_start_and_whether_it_panicked` builds a passing and a panicking `Uat` (via `catch_unwind`) and asserts the exact log lines. It fails if `passed` is inverted or dropped, or if the `scenario`/`start`/`passed` keys drift from what `parse` reads.
- `LOG_STARTED` truncation untested — fixed: `a_run_empties_the_log_once` seeds a stale line and logs twice; it fails if the log is never emptied or is emptied on every line.
- The refactor (`dir` threaded through `log_line`, `relative` and `Uat`) introduced no new defect. `relative` is now tested without the global path.

Residual (not blocking): the `step`/`file` keys written by `shot` are not asserted against the reader, because `shot` needs a render. `relative` and the parser tests cover each half separately.

VERDICT: accept

KANBAN-DONE T-03
