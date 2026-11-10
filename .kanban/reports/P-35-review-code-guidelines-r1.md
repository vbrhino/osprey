# P-35 review — code-guidelines (r1)

Checked: `git diff 30a285c 1f193b4 -- src` (main...HEAD also carries .kanban noise).
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`: clean.
- `cargo test -q`: 512 passed, 0 failed.
- No `#[allow]` added. No new clones/allocations; bodies are moves.
- `pub(super)` items are all used from a sibling module, app.rs or tests; none could be private.
- app.rs is 231 lines.

Findings: none.

VERDICT: accept

KANBAN-DONE P-35
