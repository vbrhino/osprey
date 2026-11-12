# T-08 review — test coverage (r2)

Delta since r1: `cb3cd5c`. It shortens two test comments and changes the hscroll check in `examples/perf_frames.rs:295` from `first > 0` to `first > frames`. `cargo test -q` is green. `grid_wide_hscroll` p95 is 1.8 ms.

The new hscroll check is sound: at 300 pt per frame and columns of at least 32 pt, the first visible column index far exceeds the frame count. It adds no new defect.

## r1 findings

1. `src/ui/grid.rs:401` / `:389`: `visible_columns` and `column_lefts` still have no table test. The edge cases are still untested: a column only partly visible at either edge, a view starting exactly on a column boundary, a view past the last column, and zero columns. **Not fixed.**
2. `src/ui/grid.rs:1336` (`an_arrow_to_a_column_out_of_view_scrolls_it_into_view`): the assertion is unchanged, `(0.0..1_200.0).contains(&(cell.x + 50.0))` on the centre of the label. A column 11 with its right edge clipped by up to about 40 pt still passes. **Not fixed.**
3. `src/ui/grid.rs:420`: dragging narrower than `MIN_COLUMN_WIDTH` is still untested. **Not fixed.**
4. `src/ui/app/view.rs:641`: still no app-level test for drag persistence. This was optional, so it does not block.

VERDICT: rework

KANBAN-DONE T-08
