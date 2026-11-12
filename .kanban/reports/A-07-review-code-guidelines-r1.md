# A-07 review — code-guidelines (r1)

Checked: `git diff build...HEAD`; `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all clean.

Findings:
- src/ui/app/connection.rs:424 — `(None, true) if is_new` guard on a tuple arm; reads fine, no defect. Optional: compute `is_new` after the match is not possible (id is consumed), so keep as is. No action.
- No clone/alloc, dead code, `#[allow]`, or if-let chains introduced. Idiom OK.
- Out of this facet, for the overseer: card scope says UUID-based account `profile-<uuid>` + migration of existing entries; the diff uses AUTOINCREMENT ids instead (no UUID, no keychain migration). Judge under the scope/functional facet.

VERDICT: accept

KANBAN-DONE A-07
