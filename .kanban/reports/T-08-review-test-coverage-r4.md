# T-08 review — test coverage (r4)

Delta since r3: merge `ad7b2d1` (build into `kanban/T-08`); grid.rs now stretches undragged columns (`GridFit`, `stretched`), `resize_handle` returns the delta and `show_grid` applies it. `cargo fmt --check` and `clippy -D warnings` are clean, and grid plus `app::tests::layout` give 40 passed.

## r1–r3 findings
1. `visible_columns` / `column_lefts` table test: unchanged, still valid. **Fixed.**
2. Arrow to an off-screen column: unchanged. 30×100 is wider than the window, so `stretched` is the identity and `given == widths`. The rule check still catches a clipped column. **Fixed.**
3. Minimum clamp: the drag is now -1000, because the 3 columns are stretched to about 360. An unclamped drag still goes far below `MIN_COLUMN_WIDTH` and fails the assertion. **Fixed.**
4. App-level persistence (optional): still open and still not blocking.

AC "drag wider, scroll out and back, width kept": `a_dragged_width_survives_scrolling_the_column_out_and_back` still drags 30×100 columns. Stretching is a no-op there, and it asserts both `widths[0] == 160` and the drawn gap. Moving the drag write from `resize_handle` into `show_grid` is covered: if the delta were dropped, the assertion would fail.

## Merge: new code
- `stretched`: has two tests, proportional/never-shrink and zero-sum. They catch a missing `.max(1.0)` and a NaN from dividing by zero.
- `GridFit` reset and drag-freezes-fit: the build layout tests run through the merged code. `a_column_dragged_by_hand_is_not_stretched_by_the_window` fails if `dragged` is not set. `a_new_result_fills_the_window_again_after_a_column_was_dragged` fails if `base` is never compared.
- Non-blocking: `src/ui/grid.rs` `widths.copy_from_slice(&given)` (the first drag starts from the stretched widths) has no test that fails without it. Suppose the line were dropped, so that the sampled widths plus the delta were kept. The grid would snap narrower on the first drag. `a_column_dragged_by_hand_is_not_stretched_by_the_window` only asserts `dragged < before - 10`, so it would still pass. Asserting `dragged ≈ before - 20` there would pin it down. This is not a card AC, and the gap was already in build's own tests, so it does not block.

No new defect in this facet.

VERDICT: accept

KANBAN-DONE T-08
