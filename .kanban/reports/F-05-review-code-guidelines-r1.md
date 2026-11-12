# F-05 review: code-guidelines (r1)

Gate: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all pass. No `#[allow]`, no dead code.

Findings (taste-level, none blocking):
- src/es/reply.rs:32 — `let _ = set.push_cell(..)` re-implements the file-local `push_cell` helper (reply.rs:357), which already swallows the `CapacityError` the same way. Second ignore site for the same error. Fine for a 41-byte constant; could share the helper if it took `&str`.
- src/es/reply.rs:22-24 — `path.split('?').next().unwrap_or_default()` duplicates the path-strip in `worker::endpoint` (worker.rs:534). Minor duplication, not a defect.
- src/es/worker.rs:260-263 — `vec![set]` allocates a one-element Vec on the rare 400 path only; negligible, hot path (`shape`) unchanged.

No borrow/clone problems, `match` used over if-let chains, no needless `String` allocs on the hot path.

VERDICT: accept

KANBAN-DONE F-05
