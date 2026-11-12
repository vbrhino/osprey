# A-05 review — code-guidelines (r1)

fmt clean, clippy `-D warnings` clean.

- src/db/worker.rs:~592 — doc comment of `check_estimated_script` re-wrapped unevenly (short first line, then long lines) — reflow; cosmetic only.
- src/db/worker.rs:~554 — `refused` mixes `Result<_, String>` (estimated) and `Refused` mapped via `.to_string()` (gate); a `match (plans.runs(), guarded)` would read flatter than the if/else-if chain. Taste, not a defect.

No dead code, no `#[allow]`, no needless clones. `Refused` import removal is correct (still used in readonly.rs).

VERDICT: accept

KANBAN-DONE A-05
