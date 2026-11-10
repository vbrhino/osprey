# N-18 review — architecture (r2)

r1 finding resolved: `src/ui/history.rs:14-18,124` a favorite now shows `★`, the rest `☆` (matches `architecture.md` window layout and `ui/explorer.rs`).

Re-check of `git diff build...HEAD`: only `src/ui/history.rs`; public signatures exactly as in `architecture.md`; `#[derive(Default)]` adds no new surface; hover card via `on_hover_ui` borrows the SQL (no per-frame copy); no store/channel/blocking call in the UI path. `cargo fmt --check`, `clippy -D warnings`, `cargo test` green (198 passed).

## Findings

None.

VERDICT: accept

KANBAN-DONE N-18
