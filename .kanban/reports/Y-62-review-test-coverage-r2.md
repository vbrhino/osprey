# Y-62 review — test-coverage, round 2

Re-review of commit 51344e5 against the round-1 findings. `cargo test -q --lib`: 2093 passed, 0 failed.

1. Fixed. `the_slow_row_threshold_survives_a_reopen_and_zero_stays_zero` covers the default when unset, a stored 250 across reopen, and 0 staying 0.
2. Fixed. `the_guard_asks_at_the_threshold_the_settings_hold` goes through `apply_settings_action` and the store for thresholds 0, 5M and 250. `the_stored_threshold_carries_into_the_next_session` covers the startup load.
3. Fixed. `a_filter_asks_when_its_column_leads_no_index_and_not_when_it_can_seek` covers an unindexed and an indexed column.
4. Fixed. `a_sort_clicked_before_the_facts_came_back_runs_unasked` covers the Loading state. `a_facts_answer_nobody_waits_for_changes_no_tab` covers a stale request id and an answer with no waiting tab.
5. Fixed. `a_ticked_box_that_was_cancelled_remembers_nothing` and `only_the_slow_question_offers_to_stop_being_asked` (Write and Override show no checkbox and keep `Confirm`).
6. Fixed. The substring SQL test is removed. A live test seeds a disabled index, a filtered index, a nonclustered leading index and a clustered columnstore, and asserts the exact leads and columnstore flag.
7. Fixed (minor). `is_null_asks_only_where_its_column_leads_no_index`.

New code in the commit: `the_row_count_the_tree_lists_travels_with_the_facts_ask` is a real test of the `known_rows` plumbing. I found no new defect.

VERDICT: accept

KANBAN-DONE Y-62
