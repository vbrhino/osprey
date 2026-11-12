# A-15 review — code-guidelines (r1)

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` — all clean.

Findings: none actionable.
- No `#[allow]`, no dead code, no needless clone; `has_scroll` generalised to `has_parameter`, no duplicate left.
- `match`/`let-else` used idiomatically; the format!-allocation occurs only on the refusal path.

VERDICT: accept

KANBAN-DONE A-15
