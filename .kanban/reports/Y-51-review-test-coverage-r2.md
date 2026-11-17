# Y-51 review — test-coverage (r2)

Lib tests: 2010 pass. Re-review of r1 findings (commit f24921a):

1. Whole-row branch untested — fixed: `a_folder_draws_its_open_and_failed_rows_whole_and_keeps_the_rows_around_them_in_order` (open + failed mid-list, tree asks, message painted, neighbours contiguous, last row reachable).
2. Only top/bottom scroll — fixed: mid-scroll asserts contiguous rows, one pitch apart, first row at panel top, row index matches scroll offset, not at either end.
3. Duplicate assertion — fixed (removed).
4. Loose bound — fixed: bounds derive from `fits = window / pitch`.
5. Perf criterion — addressed: `examples/perf_load.rs` reports p95 against a 1.0 ms budget (`idle_over`); a measurement tool, not a CI gate — acceptable.
6. `count` guard untested — fixed: same-revision grown profiles → builds 4.
7. Multiple folders — fixed: `two_long_folders_scroll_their_rows_one_viewport_at_a_time`.

No new defect found in the changed tests.

VERDICT: accept

KANBAN-DONE Y-51
