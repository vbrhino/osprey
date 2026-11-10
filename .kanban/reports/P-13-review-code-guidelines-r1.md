# P-13 review — code-guidelines (r1)

Scope: `git diff build...HEAD` (only `src/ui/cell_view.rs`). `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` clean; `cargo test --lib cell_view` 13/13 pass. No `#[allow(..)]`, no dead code; public API matches `architecture.md` exactly.

## Findings (all non-blocking)

- `src/ui/cell_view.rs:161` — `out.push_str(&format!("{prefix}:{local}"))` builds a throwaway `String` per prefixed name/attribute — push `prefix`, `':'`, `local` straight into `out` (clippy `format_push_string`).
- `src/ui/cell_view.rs:85,144` — `INDENT.repeat(depth)` allocates a fresh `String` per element and again per text line; a small `push_indent(out, depth)` loop writes into `out` without allocating.
- `src/ui/cell_view.rs:113-116` — `.filter(is_element).count()` walks every child just to test for zero; `.any(|c| c.is_element())` short-circuits and reads as the question asked.
- `src/ui/cell_view.rs:136-146` — `if child.is_element() {..} else if child.is_text() && let ..` dispatches on node kind; `match child.node_type()` (`Element` / `Text` / `_`) states that intent directly, per the "match over if-chains" standard.
- `src/ui/cell_view.rs:49` (observation, contract-bound) — `show_cell` re-parses and re-allocates the whole value on every frame (`prettify` returns an owned `String`, `Text` included via `to_owned()` at :37). For an NVARCHAR(MAX) cell that is a full JSON/XML parse at 60 fps. The signature is fixed by `architecture.md`, so not a defect of this card; the caller card that wires the viewer in should cache `(Pretty, String)` per opened cell.

VERDICT: accept
KANBAN-DONE P-13
