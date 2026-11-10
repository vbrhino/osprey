# P-06 review — code-guidelines (r1)

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all clean. No `#[allow]`, no dead code, no needless clones added (`columns.clone()` is pre-existing).

Findings (minor, non-blocking):
- src/db/worker.rs:~518 — doc of `Ended` still says "How an `Execute` ended"; it now also covers `Explain` — stale doc.
- src/db/worker.rs:~218-255 — `Execute` and `Explain` arms repeat the same 8-line `query(...)` call; could share via one arm computing `(guarded, plans)` — taste only.
- tests/live.rs (read-only estimated test) — failure message "the plan left its backstop transaction open" is inverted: the `@@TRANCOUNT = 1` is the probe query's own transaction; message misleads on failure.

VERDICT: accept
KANBAN-DONE P-06
