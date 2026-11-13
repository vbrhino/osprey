# Y-06 implement r1

## Changed
- `src/ui/grid.rs` only. No public API change; row pick state is private (`RowPick`, kept in egui temp data, dropped when row count, column count or sort changes).
  - `#` click: pick row; Shift: range from anchor; Ctrl/Cmd: toggle. Picked rows drawn selected. Cell click/arrow clears the pick.
  - Ctrl/Cmd+C: picked rows (header first), else block (no header), else cell. Ctrl+Shift+C: current row. Text-edit guard kept.
  - Context menu `Copy` / `Copy with header` on picked rows and on a block.
  - TSV built in one place (`tsv_lines` via `export`, with `order` so copies follow the screen); `row_tsv` now uses it.
  - 5 new tests: range copy, toggle, sorted order, block vs cell, focused text edit (verified it fails without the guard).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1530 lib tests pass).

## Open
- Context-menu entries have no test (not in acceptance criteria).

KANBAN-DONE Y-06
