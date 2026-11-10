# P-10 review — code-guidelines (r1)

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: all clean (314 passed). No `#[allow]` added.

Findings:

- src/ui/app.rs:359-366 / 681 — `show_confirm` copies the script with `dialog.sql().to_owned()` while the dialog is dropped right after; a consuming accessor (`into_sql`) on `ConfirmDialog` would move it. Minor (one clone per confirmed run, not hot). Taste.
- src/ui/app.rs:337-339, 654-657 — the `connected.as_ref().is_some_and(|p| p.cfg.read_only)` expression is written twice (`run`, `show_editor_bar`); a small `fn read_only(&self) -> bool` removes the duplication. Taste.
- src/ui/app.rs:778 — `CANCELLING.to_owned()` allocates per frame while cancelling; `status_text` already returns `String`, so consistent. Not actionable.

Outside this facet (for the functional reviewer, not blocking here):

- src/ui/app.rs:182-188 — `Event::Disconnected` resets `confirm_writes` but not `override_on` or `confirm`. An override ticked (or a dialog left open) before disconnecting survives into the next connection, possibly another read-only profile. Reset both there (and on `Connected`).

VERDICT: accept

KANBAN-DONE P-10
