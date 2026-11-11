# F-12 implement r1

## Changed
- `src/model/copy_as.rs` (new): `CopyAs {InList, Insert, Markdown, Json}`, `CopyAs::ALL`, `label()`, `copy_as(rs, order, kind, col, table)`. NULL → `NULL`, `'` doubled, numeric-typed columns bare (only if the value parses as finite number), else `N'..'`. Markdown/JSON via `export`. Tests: IN-list literals, non-number stays quoted, INSERT column/row order, 100k cells < 1 s.
- `src/model/mod.rs`: `pub mod copy_as`.
- `src/ui/grid.rs`: cell right-click menu (now always) has `Copy as` submenu → `GridAction::CopyAs {kind, col}`; filter entries only when filterable.
- `src/ui/app/view.rs`, `src/ui/app/export.rs`: `copy_set_as` copies whole set in display order (IN-list reads clicked column; INSERT uses `insert_table`); >100 000 rows → same copy_error as Copy menu. Test in `tests/export.rs`.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` → green (1106 passed).

## Open
- Selection is a single cell in this grid, so "selection" = whole displayed result set (IN-list: clicked column). No multi-cell selection added.
- Existing file-export INSERT still quotes numbers (unchanged).

KANBAN-DONE F-12
