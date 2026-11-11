# R-08 review — code-guidelines (r1)

Checked: `cargo fmt --check` clean, `cargo clippy --all-targets -- -D warnings` clean, no `#[allow]` in `tests/uat/`, no dead code, no `src/` change.

Findings:
- none blocking.
- tests/uat/support.rs:16 — `PASSWORDS` is process-global; scenarios in one binary run in parallel threads and each `start` overwrites it. Harmless today (same env password per kind, ids equal) but breaks if profiles ever differ per scenario. Nit, not a defect.

VERDICT: accept
KANBAN-DONE R-08
