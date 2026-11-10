# P-05 review — code-guidelines (r3)

Scope: `git diff 2a6cea7..HEAD` (c20ad92, fb12ea3) — `tests/live.rs` only; `src/` unchanged since r2. `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` clean; `cargo test -q` green (276 passed, 30 live ignored).

## r2 findings
None open; r2 accepted.

## Changes since r2
- `scratch_login` / `drop_scratch_login` helpers replace the duplicated create/drop SQL; each cancel test owns its login const. No duplication left, no dead code, no `#[allow]`.
- `a_reconnect_that_cannot_move_back_reports_the_database_it_landed_in`: borrows, no needless clones; cleanup runs after the assertions, consistent with the sibling test.

No new defects.

VERDICT: accept

KANBAN-DONE P-05
