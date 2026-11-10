# N-18 review — architecture (r1)

Scope check: `git diff build...HEAD` touches only `src/ui/history.rs` (`ui/mod.rs` already had `pub mod history`). Public items match `architecture.md` exactly (`HistoryAction`, `HistoryPanel::{new, filter, set_entries, show}`, `preview`, `relative_time`); extra `Default` impl is the clippy `new_without_default` companion, not new surface. No store call, no channel, no blocking work in `show`; previews are computed once in `set_entries`, not per frame. `chrono`/`egui` already in `Cargo.toml`. `cargo fmt --check`, `clippy -D warnings`, `cargo test` green (197 passed).

## Findings

- `src/ui/history.rs:14-18,128` — star glyphs inverted: a starred entry shows `☆` (hollow), an unstarred one `★` (filled). `architecture.md` "Window layout" draws the favorite history row as `★ SELECT …`, and `ui/explorer.rs:463-466` marks starred objects with `★`. The user sees favorites as the hollow ones, opposite to the explorer panel next to it. Fix: favorite → `★`, not favorite → `☆` (rename constants to what they show, e.g. `STARRED`/`UNSTARRED`).

VERDICT: rework

KANBAN-DONE N-18
