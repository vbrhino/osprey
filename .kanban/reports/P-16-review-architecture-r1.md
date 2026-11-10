# P-16 review — architecture (r1)

Scope checked: `git diff build...HEAD` touches only `src/ui/editor.rs` (card's file) and `src/ui/app.rs` (compile fix for the new `show` signature). No `Cargo.toml`, `lib.rs` or `mod.rs` change. `EditorAction` and `Editor::show(&mut self, ui, catalog: &[CatalogObject]) -> Option<EditorAction>` match `architecture.md` exactly. New helpers (`Completion`, `Keys`, `request_keys`, `apply_candidate`, `popup_pos`, `show_popup`) are private, no traits or generics. Completion runs `ui::complete::complete` on the UI thread over an in-memory slice, only when triggered or open: no blocking, no channels, no shared state. `cargo fmt --check`, `clippy -D warnings`, `cargo test`: green (458 passed).

Findings:

- `src/ui/app.rs:894-895` — the new comment says "the plan and definition requests need the objects of the current database"; an Explain needs no catalog objects (P-21 wires it, P-18 wires the catalog and definition). Misleading for the cards that pick this up; reword to "Explain and GoToDefinition are handled by P-21/P-18" or drop it. Non-blocking.

VERDICT: accept

KANBAN-DONE P-16
