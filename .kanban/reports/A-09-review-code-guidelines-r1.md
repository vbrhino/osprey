# A-09 review — code-guidelines, round 1

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: all clean. No `#[allow]`, no dead code.

Findings (minor, taste-level):

- src/kv/reply.rs:147 — `text_of(field).to_ascii_lowercase()` allocates a `String` per `CONFIG GET *` row; `eq_ignore_ascii_case` for the two names plus a case-insensitive `contains` would borrow instead. Not hot, so optional.
- src/ai/context.rs:36-43 — "no server name" is encoded as `server_name: String::new()` and re-checked with `is_empty()` in the renderer; an empty-string sentinel instead of `Option`/omitting the field. Works, but implicit.
- src/ui/settings.rs:723-730 — `DragValue.changed()` fires on every drag tick, so each frame of a drag writes to SQLite and reloads providers (`apply_settings_action` → `reload_ai_providers`). Prefer committing on `drag_stopped()`/`lost_focus()`.
- src/ui/app/ai.rs:176-178 — doc comment of `ai_context` is spliced mid-sentence ("...only when it is set to: its SQL and..."); reword.
- src/ui/app.rs:537 — `.ok()` swallows a store error when reading the retention; falls back to the default silently. Acceptable.

No defect in this facet.

VERDICT: accept

KANBAN-DONE A-09
