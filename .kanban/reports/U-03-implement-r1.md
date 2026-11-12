# U-03 implement r1

## Changed
- `src/ui/app/view.rs`: fold buttons (`Hide connections`, `Hide history and AI`), strip panels with
  `Show connections` / `Show history and AI` (40 pt), Cmd/Ctrl+B and Cmd/Ctrl+Alt+B, `set_folded` persists.
  `show_side_panel` now returns whether fold was clicked. Old width kept: egui PanelState/fraction untouched while folded.
- `src/ui/app.rs`: `connections_folded`, `side_folded` fields, read from store at start.
- `src/store/settings.rs`: `panel_collapsed` / `set_panel_collapsed` (public, not in architecture.md), stored as
  `db_settings` rows with server_name "" (no migration; db.rs is outside the boundaries). Store test added.
- `src/ui/icons.rs`: added `CARET_LEFT` (outside listed boundaries; no left caret existed); `ALL` count 37 -> 38.
- `src/ui/app/tests/layout.rs`: kittest fold/unfold at old width (both panels); shortcut + store test.
- `tests/uat/panels.rs` (+ `mod panels` in main.rs): UAT scenario, no server needed, `#[ignore]` like the others;
  screenshots in `target/uat/folded_panels_leave_a_strip_that_brings_them_back/`.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` -> green (1292 passed).
UAT run with `cargo test --test uat folded -- --ignored` -> passed; strip + button visible in 02-both-folded.png.

## Open
- Restart survival is tested at store level only (as the card asks); App reads it in `with_worker`.
- Deviations above: icons.rs edit, db_settings sentinel rows.

KANBAN-DONE U-03
