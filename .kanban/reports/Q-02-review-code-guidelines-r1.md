# Q-02 review — code-guidelines (r1)

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: all pass (616 passed).

Findings:
- src/ui/theme.rs (pill) — `text.to_owned()` allocates a `String` every frame per pill — `LayoutJob::simple` needs an owned `String`, so it is unavoidable without caching; fine until pills sit in a hot loop (Q-03+). Not a defect.
- src/ui/theme.rs:~38 — `PILL_PADDING_Y` has no doc line, unlike its neighbours — taste only.

No `#[allow]`, no dead code, no needless clones, no `if let` chains. Acceptance criteria 1–5 are covered by code and tests.

VERDICT: accept

KANBAN-DONE Q-02
