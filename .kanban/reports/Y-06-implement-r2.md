# Y-06 implement r2

## Changed (`src/ui/grid.rs` only)
Review findings (test-coverage) addressed with kittests through `show_grid`, no private-helper tests:
- `shift_replaces_ctrl_shift_adds_and_ctrl_click_moves_the_anchor`: Shift replaces the range, Ctrl+Shift adds, Ctrl-click moves the anchor.
- `a_cell_click_or_an_arrow_key_drops_the_row_pick`.
- `a_pick_does_not_survive_a_new_sort`.
- `the_row_menu_copies_with_and_without_header`: opens the menu on a picked `#` cell, clicks `Copy` and `Copy with header`.
- Code-guidelines nits: `use std::collections::BTreeSet`; corrected `picked_text` doc.
- Mutation-checked: dropping the anchor assignment, the cell-click clear, the shape filter and the Shift clear each fail a test.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (45 grid tests).

## Open
- `row_tsv` stays public (listed in architecture.md) though only tests use it.
- Ctrl+Shift+C ignores picked rows (out of card scope).

KANBAN-DONE Y-06
