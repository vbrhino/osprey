# P-13 review — architecture (r1)

Scope checked: `git diff build...HEAD` touches only `src/ui/cell_view.rs` (the file `architecture.md` assigns to P-13). No `Cargo.toml`, `lib.rs`, `mod.rs` or other module changes; `serde_json` and `roxmltree` were already pinned. `Pretty`, `prettify`, `show_cell` match the fixed signatures exactly; helpers are private free functions, no traits/generics added. No threads, channels or DB access. `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` clean; 13 cell_view tests pass.

## Findings

- `src/ui/cell_view.rs:49` — `show_cell` runs `prettify` (full JSON/XML parse + re-serialise) on every frame it is shown. — For multi-MB NVARCHAR(MAX)/XML values, which are this card's target, each repaint while the viewer is open (pointer move, scroll) re-parses the whole value on the UI thread, eroding "the UI never blocks". Non-blocking: egui repaints reactively and the fixed signature takes no state; fix without changing the signature by memoising on the value through egui's cache (`ctx.memory_mut(|m| m.caches.cache::<egui::util::cache::FrameCache<(Pretty, String), Prettifier>>().get(value))`) or leave to the caller card if it is measured to matter.

VERDICT: accept
KANBAN-DONE P-13
