# A-06 review: code-guidelines (r1)

Checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: all pass.

Findings:
- src/sql/readonly.rs (check_proc doc) — "optionally qualified by `sys.` and by nothing more" is clumsy; say "must be a single bare name, optionally prefixed by `sys.`" — wording only, not a defect.

No `#[allow]`, no dead code, no needless allocation, no clone; deny list stays alphabetical; tests cover every named criterion.

VERDICT: accept
KANBAN-DONE A-06
