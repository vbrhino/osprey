# M-09 review — test-coverage, round 2

Checks: `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test` green (6 grid tests).

## Round-1 finding

- Wrong column index in cell lookup — fixed. `each_column_measures_its_own_cells` (src/ui/grid.rs:132): `cell(row, 0)` gives `[2.0, 2.0]`; a row/column stride swap reads different cells; both fail against `[2.0, 6.0]`.

## New defects from the fix

None. `null_chars` hoist and `to_string()` change behave the same as before; NULL test still covers the first.

VERDICT: accept
KANBAN-DONE M-09
