# Q-14 review — test-coverage r2

Re-review of e6aaa0a against r1. `cargo test -q`: 701 passed, 0 failed.

r1 findings:
1. Fixed. app tests `a_run_in_a_tab_of_another_connection_is_refused` (nothing sent, session status kept, tab Idle, status line, history unchanged) and `a_plan_request_in_..._is_refused`; `a_run_on_a_stored_profile_reports_under_its_own_id` and `disconnecting_ends_the_run_of_the_stored_profile` cover a real id through `tab_profile_id` and the Disconnected wiring. Dedup into `start_query_in_tab` introduced no defect.
2. Fixed. `a_tab_with_no_connection_takes_the_run_of_the_open_connection`.
3. Fixed. `a_new_run_on_a_connection_replaces_the_tab_it_ran`.
4. Fixed. `closing_a_tab_shifts_every_running_tab_around_it` (three profiles, close before/at a running tab).
5. Fixed (no-running-profile case: `disconnected_of_a_connection_running_nothing_changes_nothing`). Stale-index branch still untested; defensive, not blocking.
6. Partly: `open_key` now asserts the reused tab's profile; non-reuse of an unbound (`None`) tab by `open_table`/`open_key` is still untested. Minor, not a defect in this facet; not blocking.
7. Was a non-finding.

New defects from the fixes: none. `show_bar` spinner refactor is UI drawing (exempt).

VERDICT: accept

KANBAN-DONE Q-14
