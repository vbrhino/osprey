# T-08 review — test coverage (r3)

Delta since r2: `89fa1e5`. `cargo fmt --check`, `clippy -D warnings` and `cargo test -q` are all green.

## r1/r2 findings

1. `visible_columns` / `column_lefts`: **fixed.** `visible_columns_include_the_partly_visible_edges` is a table test that covers:
   - a column partly visible at either edge;
   - a view that starts and ends on a column boundary;
   - a view ending exactly where the next column starts;
   - a view starting in the gap between columns;
   - one point of the last column visible;
   - a view past the last column;
   - zero columns;
   - the minimum width applied in `column_lefts`.

   It would catch a `<=`/`<` swap in either predicate. For example, with `first` using `<`, `view(110,210)` gives `0..2` instead of the expected `1..2`.
2. Arrow-key assertion: **fixed.** The test now finds the vertical rule at the right edge of column 11, the first one after its header centre, and asserts it is at or before 1200. A clipped column now fails, and so does a missing rule (`is_some_and`).
3. Drag narrower than the minimum: **fixed.** `a_drag_narrower_than_the_minimum_stops_at_the_minimum` drags -200 and asserts `widths[0] == MIN_COLUMN_WIDTH`.
4. App-level drag persistence was optional and is still open. It does not block.

The extracted `drag_first_edge` helper keeps the original drag test's behaviour (it still asserts 160 and then the gap). No new defect.

VERDICT: accept

KANBAN-DONE T-08
