# A-21 review — code-guidelines, r1

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: clean. No `#[allow]`, no dead code added.

Findings (minor, taste):
- src/db/worker.rs:1035 (`cancellable`) — repeats the poll loop of `wait_for` (:1019); one could call the other (`wait_for` = `cancellable` + result mapping) — two copies of the same cancel-poll logic drift apart.
- src/db/worker.rs:310 — `message == CANCELLED` compares an error string to detect a cancel; stringly typed. Acceptable here since `read` returns `Result<_, String>` like the rest of the fixed reads.
- src/db/worker.rs:352 (`reader`) — takes `cancel` for its `USE` drain although every caller already runs it inside `cancellable` via `read`; the extra parameter is redundant (harmless).

None is a defect.

VERDICT: accept

KANBAN-DONE A-21
