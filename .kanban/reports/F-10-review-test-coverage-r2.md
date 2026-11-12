# F-10 review — test-coverage, round 2

`cargo test -q`: all pass (1156 in the main suite).

Round 1 findings:
1. CE version: fixed. `properties_are_read_from_the_places_the_server_puts_them` and `parsed_properties_reach_the_property_table` use fixtures with `CardinalityEstimationModelVersion` and assert `Some(150)` and "120".
2. Grant fallback: fixed. The granted, desired and serial-desired branches and the missing `MemoryGrantInfo` are all asserted.
3. Property rows from parsed XML: fixed. Rows, memory, DOP and CE are asserted, the differ count is 4, and an identical pair has no differing row.
4. Object and warnings differ: fixed. `a_changed_object_or_warning_marks_the_pair`.
5. Tab-vs-tab: fixed. `a_live_plan_compares_with_the_plans_of_another_tab` also covers an unreadable document being skipped.
6. Error branch: fixed. `an_unreadable_file_leaves_the_open_comparison_and_says_why`.
7. Statement-count mismatch: fixed. The UI now announces it, and `statements_one_side_lacks_are_announced_not_dropped` asserts the text.
8. Clearing on tab switch and on run: fixed. `a_comparison_ends_when_another_tab_or_a_new_run_takes_over`.
9. Close button: fixed. `closing_the_comparison_shows_the_plan_again` clicks it.
10. Operator-count assertion: removed.

No new defects in the added tests.

VERDICT: accept

KANBAN-DONE F-10
