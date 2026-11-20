# Y-60 review — architecture, round 1

Checked: `git diff build...HEAD` (17 files). fmt, clippy `-D warnings` and `cargo test -q` all green (2047 unit tests pass).

- Scope: only `src/ui/*` and `src/ui/app/tests/{cursors,mod}.rs` change. No `Cargo.toml`, `lib.rs`, store or DB code. No threading or channel changes.
- Placement: `interact_cursor`, `clickable` and `glyph` live in `theme.rs`, as the "Pointer and speed search" section of `architecture.md` says. Signatures match: `clickable(Response) -> Response`; `glyph(ui, icon, name) -> Response`, hover sense only.
- `icon_label` stays for the toggling carets (index_tree, topic_tree). `glyph` replaces it at the ignored-click sites (lock, plugs, kind glyph, funnel, magnifier, read-only chip).
- Grid: cells and row numbers untouched. The existing `open` column hand now goes through `clickable`, and the resize edge is untouched.
- No new abstractions, traits or generics. `clickable` is a one-line helper, used consistently.

Findings (none blocking):
- `.kanban/architecture.md` lists no `clickable`/`glyph` signatures in the `ui/theme.rs` block (~line 866). Only the prose at ~1616 names them. Document-only; nothing in code to change.

VERDICT: accept

KANBAN-DONE Y-60
