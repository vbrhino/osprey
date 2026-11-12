# T-12 review — code-guidelines r1

Checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all clean. No `#[allow]` added. No `ResultSet` `.clone()`/`.cloned()` left in non-test `src/ui` (the remaining `.clone()` hits are `String`s and settings).

Findings:
- src/ui/app/ai.rs:200 — `.map(|set| &**set)` — the double deref is cryptic; `.map(Arc::as_ref)` says the same thing. Taste only, not a defect.

VERDICT: accept

KANBAN-DONE T-12
