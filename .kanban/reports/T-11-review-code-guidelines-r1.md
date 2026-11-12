# T-11 review — code-guidelines, round 1

Checked: `git diff build...HEAD`; `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all clean (1304 passed). Bodies are moved verbatim; only visibility widened to `pub(super)`. No `#[allow]`, no dead code, no body changes.

Findings:
- src/ui/app/events.rs:3 — `use super::*;` — the only glob import among the `app/` submodules (`details.rs`, `export.rs` import explicitly); it hides what the file depends on. Taste/consistency only; not a defect.
- src/ui/app/events.rs:7 — `drain_ai_events` moved too, though the card scope list does not name it — scope drift, but still a pure move and fits the file; flag for the overseer.

VERDICT: accept

KANBAN-DONE T-11
