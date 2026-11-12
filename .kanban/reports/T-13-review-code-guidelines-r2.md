# T-13 review: code-guidelines (r2)

Checked: `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` clean.

r1 findings:
- query.rs use order — fixed (ff45e2f).
- poll_next/`surfaces` duplicated predicate — still there, non-blocking; both updated consistently (DoneProc dropped in both).
- `Clone` on `TokenInfo` — unchanged, cosmetic.

Fix delta (DONE/DONEINPROC only, lib.rs doc matches code): no new defect, no `#[allow]`, no dead code.

VERDICT: accept

KANBAN-DONE T-13
