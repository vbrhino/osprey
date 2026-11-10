# P-21 review — test-coverage r2

fmt, clippy, tests green (559 passed).

r1 findings, all fixed in c804f6b:
- gate allows actual plan -> `an_actual_plan_the_gate_allows_goes_out_at_once` (actual=true, own query id, not logged).
- override + actual plan -> `an_actual_plan_asks_for_the_override_and_answers_with_a_plan_request` (Override kind, override spent, Explain not Execute).
- busy -> `a_plan_request_waits_for_the_connection_to_be_free` (no server, running, open question).
- partial parse -> `a_refused_showplan_keeps_the_plan_that_parsed` (1 plan, tab Plan, error shown).
- tab guard -> `an_unparsable_plan_says_so_in_the_status` asserts `Set(0)`.
- clear_results -> `the_next_query_drops_the_plan_on_screen` (plans, plan_error, tab).
- estimated route -> `an_estimated_plan_…` asserts query id; actual route asserts not logged.
- menus/viewer on Plan tab -> `the_plan_tab_offers_no_export_and_no_cell_viewer`.
- plan-only result -> `a_plan_without_result_sets_still_gets_its_tab`.
- Plan-tab click (trivial) left; not blocking.

New code (`refused.is_none()` first-error rule, `send_explain` spending override on actual) introduces no defect.
Non-blocking: no test for the override spent when an actual plan passes the gate directly (writable connection, override ticked).

VERDICT: accept
KANBAN-DONE P-21
