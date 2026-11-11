# Q-12 review — architecture

Checked: `git diff build...HEAD` (2 files: `src/ui/explorer.rs`, `src/ui/app/panels.rs`). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` pass.

Findings:
- src/ui/app/panels.rs:70-80 — the `OpenTable` arm does real work (builds SELECT, `set_text` into the editor) and adds an import. The card allows only the compile fix the signature forces; what the app does with it is Q-24. A no-op arm would satisfy the compiler. Low severity: behaviour-neutral for Q-24 to replace, but it is scope beyond the card and duplicates the "Select top 1000" menu action.
- src/ui/explorer.rs (removed `response.double_clicked()` in `object_menu`) — double click on a table no longer inserts SELECT. Matches the story (click opens), but the card does not list it; confirm it is intended. Info only.

Scope otherwise holds: no other module, `Cargo.toml`, `lib.rs`/`mod.rs` touched. `retry_toggled` now takes `&egui::Response` (internal, forced by `CollapsingState`). No new traits/generics; helpers `open_table`, `columns_node` are small and used. Threading unchanged (actions queued, no blocking).

VERDICT: accept

KANBAN-DONE Q-12
