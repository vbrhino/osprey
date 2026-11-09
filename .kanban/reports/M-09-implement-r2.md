# M-09 — implement r2

## Changed
- `src/ui/grid.rs` only (commit `e85ad06`, +13/-3 on top of r1 `309bb2e`).

### test-coverage finding (column index not covered)
New test `each_column_measures_its_own_cells`: 2 columns × 2 rows,
`["a","b"]` / `[Some("xx"), Some("y"), Some("z"), Some("wwwwww")]` → `[2.0, 6.0]`.
Each column's width comes from its own cells, wider than its header and different from the other column's.
Mutation-checked: changing `rs.cell(row, col)` to `rs.cell(row, 0)` makes this test fail (verified, then reverted).

### code-guidelines nits
- `NULL_TEXT.chars().count()` hoisted out of the sampling loop into `let null_chars`.
- `format!("{}", row_index + 1)` → `(row_index + 1).to_string()`.

### architecture nit (not changed)
`show_grid` keeps `.at_least(MIN_COLUMN_WIDTH = 32.0)` on data columns: the brief fixes that exact
builder chain (`Column::initial(w).at_least(32.0).clip(true)`), so the floor stays the grid's own bound
and `column_widths`' `min` stays the caller's. `MIN_COLUMN_WIDTH` is documented as the grid's floor.
Say the word and I'll drop `at_least` from data columns and rely on the passed `min`.

## Verification
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
Green, chain exit 0: no fmt changes, no clippy warnings, `21 passed; 0 failed; 1 ignored` (6 grid tests).

## Open
- Row numbers display 1-based (`row.index() + 1`); row-number column fixed at 48 pt.
- `clamp(min, max)` panics if a caller passes `min > max` — caller contract (M-13).
- `show_grid` keeps a `debug_assert_eq!` that `widths.len() == rs.columns().len()`.

KANBAN-DONE M-09
