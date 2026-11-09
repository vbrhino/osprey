# M-09 review — test-coverage, round 1

Checks: `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test` green (5 grid tests).

Per criterion:
- header vs cell, chars not bytes: covered (`width_follows_the_longer_of_header_and_cell`, `width_counts_characters_not_bytes`: byte count gives 10, not 7).
- NULL = 4 chars: covered (`null_counts_as_four_characters`: 0-length NULL gives 4, not 8).
- first `sample_rows` only: covered, including off-by-one (sample 1 → 1, sample 2 → 20).
- `chars * char_width` clamped: covered (char_width 2.0 / 8.0, both clamp ends).

## Findings

- src/ui/grid.rs:119 (`width_follows_the_longer_of_header_and_cell`) — no test catches a wrong column index in the cell lookup. Mutating `rs.cell(row, col)` to `rs.cell(row, 0)` passes all 5 tests: in this test col 1's header (18) already beats col 0's cell (15), and every other test has one column. Same for a row/column stride bug, since no test has more than one row *and* more than one column. — Each column measures its own cells, and this is the one per-column behaviour of `column_widths`. Fix: a 2×2 case where each column's width comes from its own cell, wider than its header and different from the other column's cell, e.g. `["a","b"]`, `[Some("xx"), Some("y"), Some("z"), Some("wwwwww")]` → `[2.0, 6.0]`.

VERDICT: rework
KANBAN-DONE M-09
