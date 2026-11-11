# A-20 implement r1

## Changed
- `src/ui/editor.rs`: run (Enter), explain (L, Shift+L) use `Modifiers::COMMAND`; completion opens on Ctrl+Space or Alt+Space; hints say `Cmd/Ctrl+Enter`; tests updated, `alt_space_opens_the_completion` added.
- `src/ui/app.rs`: quick search on `COMMAND+P`.
- `src/ui/app/panels.rs`: `COMMAND+T` adds a tab, `COMMAND+W` closes the tab on screen.
- `src/sql/batch.rs`: `GO n` repeats the batch n times (`GO 0` drops it); n > 1000 or non-numeric stays in the batch (server refuses). Tests added.
- `src/ui/tabs.rs` (outside Boundaries): added `pub fn close_active` — `Tabs.active` is private and no accessor exists, so Cmd+W had no other way to close the shown tab.
- Tests: `src/ui/app/tests/{tabs,catalog,tree,redis}.rs` (`command_w_closes_the_tab_on_screen`, `command_enter_asks_the_app_to_run`, existing P/T tests moved to COMMAND).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1069 passed).

## Open
- `ai_panel.rs`/`palette.rs` Ctrl+Enter left on CTRL (out of boundaries).
- Acceptance "kittest" met with the existing frame_of harness, not egui_kittest.

KANBAN-DONE A-20
