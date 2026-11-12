# U-02 implement r1

## Changed
- `src/ui/app/view.rs`: left/right panels keep their width as a fraction of the window (`fit_panel`, `remember_panel`, private). A window resize drops the stored panel width so it is re-derived from the fraction; a hand drag updates the fraction.
- `src/ui/grid.rs`: `show_grid` widens never-dragged columns to fill the grid (`GridFit`, `stretched`, private); a hand-dragged column freezes the widths. Signature unchanged.
- `src/ui/app/tests/layout.rs` (new) + `mod layout;` in `tests/mod.rs`: 4 kittest tests (panels and results area grow 900→1800; hand-dragged panel keeps its fraction; small grid fills after growth; dragged column is not stretched).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — all green (1283 passed).

## Open
- Editor (top panel) height is not scaled; only widths were in scope.
- The row-number column is not stretched and a drag on it does not count as a column drag.

KANBAN-DONE U-02
