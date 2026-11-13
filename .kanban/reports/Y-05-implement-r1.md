# Y-05 implement r1
- `src/ui/grid.rs`: `header_height = row_height + 2 * ui.spacing().button_padding.y`, passed to `.header(..)`. Body rows unchanged.
- Test `a_header_label_lies_inside_its_cell` (+ `Drawn.cut` helper): no painted text exceeds its clip rect. Verified failing with the old height (`cut: ["right"]`), passing now.
- Click-to-sort and right-click filter menu: existing tests `a_header_click_asks_to_sort_that_column`, `a_header_menu_offers_to_filter_that_column` still green.
- Trees: `index_tree.rs` rows are labels, not padded buttons; same cause absent, not changed.
- Verification: `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` all green.
- Open: UAT PNG check is the overseer's.

KANBAN-DONE Y-05
