# F-14 review — test-coverage (r2)

`cargo test -q`: all pass (1153 lib tests). Status of r1 findings:

1. `grouped` — fixed: `the_count_groups_thousands_and_waits_with_a_placeholder` asserts `1 204 of 1 204` and the `…` placeholder.
2. Clearing — fixed: `emptying_the_text_shows_every_row_again` and `the_close_button_shows_every_row_again` added next to the Esc test.
3. Comment and mixed ASCII/non-ASCII arms — fixed: comment states the real contract; `ascii_and_non_ascii_cells_and_needles_mix` added.
4. `base` beyond the set — fixed: `a_base_beyond_the_set_is_clamped`.
5. Threaded path — fixed: big set now non-ASCII, reversed base, accented needle.
6. Perf scenario — fixed: `perf_core.rs` errors when the filter keeps 0 or all rows.
7. Cell viewer under a filter — fixed: `the_cell_viewer_reads_the_row_the_filter_shows`. Aggregate under a filter is still untested; not an acceptance criterion and it goes through the same `order_of`, so left as a note, not a defect.
8. Stale answers / running — fixed in substance: `the_rows_kept_are_those_of_the_final_text`, `nothing_is_filtered_while_the_query_streams`. A row-count/sort change mid-flight is untested; note only.
9. Ctrl+F — fixed: `ctrl_f_opens_only_on_a_set_and_keeps_the_text`.
10. Sort on a filtered set — fixed: header arrow asserted. The test still cannot tell "sort kept rows" from "re-filter on sorted base", but both give the same user-visible result, so no defect.

New in the rework: cancel flag has `a_cancelled_scan_stops_early`. No new defect found in the added tests.

VERDICT: accept

KANBAN-DONE F-14
