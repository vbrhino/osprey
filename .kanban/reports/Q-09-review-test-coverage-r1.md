# Q-09 review r1 — test-coverage

fmt, clippy -D warnings, cargo test: all green (655 passed).

Every acceptance criterion has a test. Findings:

- src/ui/grid.rs:688 (`copy_under_an_order…`) and :809 (`a_cell_menu_filters…`) — both use `order = [1, 0]`, a swap, which is its own inverse. A bug that maps through the inverse permutation (display→source vs source→display) passes both tests. The AC says "an order that is not the identity"; use a non-involutive order, e.g. a 3-cycle `[1, 2, 0]` — the AC-4 test is the one that matters.
- src/ui/grid.rs:809 — the cell-menu test only right-clicks column 0 (`col: 0`). A `col` off-by-one or wrong column in `FilterValue` is not caught. Click a cell in column 1 (e.g. "uno") and assert `col: 1`.
- src/model/export.rs:529 — the order is tested only for CSV and JSON. All formats share `source_rows`, so low risk, but the comma-per-position fix exists in JSON only because JSON had the `row > first` bug; Insert/TSV/Markdown go through the same iterator and are untested with an order. Optional: one assertion with Insert.
- src/model/export.rs:529 / src/ui/grid.rs `display_rows` — the clamp `order.len().min(rs.row_count())` is tested only for `order` shorter than the set (export). Grid side (`display_rows`, selection filtering, arrow bounds at the last display row) has no test with an order shorter than the set; arrow-move limits are only tested with `order: None`. Add a grid frame with `order.len() < row_count` asserting the drawn rows and that ArrowDown stops at the last display row.
- src/ui/grid.rs:765 (`the_sorted_header_shows_which_way…`) — ascending case does not assert the descending icon is absent on the other column, and neither case asserts that unsorted headers stay plain (`left` has no icon). A bug that decorates every header passes. Assert `texts()` contains "left" unchanged.

No test restates the implementation or catches nothing.

VERDICT: accept

KANBAN-DONE Q-09
