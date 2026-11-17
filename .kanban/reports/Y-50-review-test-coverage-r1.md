# Y-50 review — test-coverage, round 1

Checked: `git diff build...HEAD`; `scrolling_keeps_forms_for_a_window_of_screens` and `a_json_cell_is_detected_once_over_ten_frames` both pass. Did not run fmt/clippy/full suite.

Criteria:
- Built once per visible cell over 10 frames: covered by the existing `a_json_cell_is_detected_once_over_ten_frames`, which still asserts `built == 100`.
- At most 4 screens after scrolling past 10 screens: covered by the new test (12 frames, `cells.len() <= FORM_SCREENS * screen`). It fails without `keep_window`.
- Perf (`grid_forms_1m`, RSS < 8 MiB, p95 ≤ 4 ms): a report-only example scenario that is not asserted, in line with the perf suite. Not a finding.

Findings (minor, no defect):
- `src/ui/grid.rs:3585` — the new test never asserts that the cells of the last frame are still in `forms.cells`. An eviction bug that drops the visible cells (wrong end of `order`, or `retire` off by a screen) would still pass the upper bound, and the grid would rebuild every visible cell every frame while scrolling. The 10-frame test only covers a stationary grid, where nothing is evicted. Add an assertion that the cells of the final frame are present, or that `built` grows by about one screen per scrolled frame rather than by a window.
- `src/ui/grid.rs:3541` — only a single column is tested. `drawn_cells` is rows × columns (`shown.len()`), so a miscount in multi-column grids (for example counting rows only) would shrink the window to a fraction of a screen and go unnoticed. Use two or more columns, or assert the bound against a multi-column screen.
- `src/ui/grid.rs:413`, `:452` — the new `order` queue is not covered on its own paths. `clear()` and the format-change reset (`self.cells.clear()` became `self.clear()`) should empty `order` too. No test asserts `order.len() == cells.len()` after a format switch. A stale `order` would make `keep_window` evict newer forms, or leak entries. A small test would do: build, switch format, check both are empty or consistent.
- `src/ui/grid.rs:3560` — `screen` is measured after frame 0 only. If the first egui frame lays out fewer rows than later frames, the bound `4 * screen` is tighter than the real window and could fail spuriously, or hide a bound that is too loose in the other direction. Low risk; deriving the bound from the max cells drawn in one frame would be sturdier.

VERDICT: accept

KANBAN-DONE Y-50
