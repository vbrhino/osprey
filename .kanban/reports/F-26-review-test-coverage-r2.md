# F-26 review — test-coverage (r2)

`cargo test -q run_on`: 10 pass.

Previous findings:
1. asked tab after cancel — fixed (`cancel_run_on` marks it STOPPED; asserted for prd).
2. cancel outside the run — fixed (`cancel_in_a_tab_outside_the_run_cancels_only_that_tab`).
3. retire / next run — fixed (`a_run_that_is_over_lets_the_next_one_open_its_tabs`).
4. NOT_READY / ANOTHER_RUNNING, queue continues — fixed.
6. TAB_GONE path — fixed (`closing_the_tab_of_an_open_question_does_not_stall_the_queue`).
5, 7, 8: low/non-blocking, not required.

No new defects in the changed code or tests.

VERDICT: accept

KANBAN-DONE F-26
