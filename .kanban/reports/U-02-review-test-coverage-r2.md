# U-02 review — test-coverage, round 2

`cargo test -q layout`: 5 pass.

Round-1 findings:

- Right panel not dragged — fixed. The drag test loops over both panels and asserts the drag moved the width.
- `fit.base != widths` reset untested — fixed. `a_new_result_fills_the_window_again_after_a_column_was_dragged` swaps in a 4-column result after a drag and asserts it fills the room.
- Column-drag test did not assert the drag took effect — fixed (`dragged < before - 10`).
- AC sizes 1800×1000 — fixed.
- Unfixed: src/ui/grid.rs:146 — `stretched` still has no unit test. `grid.rs` has a `mod tests` (line 531) but nothing touches `stretched`. Zero-sum guard, `.max(1.0)` (never narrower than sampled), empty slice and proportional scale are only reached through the grow case. A change to `.max(1.0)` or to the guard passes all five kittests. Add a unit test next to the helper.

New defects from the fixes: none.

VERDICT: rework

KANBAN-DONE U-02
