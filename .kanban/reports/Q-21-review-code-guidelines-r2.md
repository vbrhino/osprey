# Q-21 review — code-guidelines (r2)

Ran: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` — all clean.

r1 findings:
- worker.rs `connect_timeout` parameter — fixed: only the `CONNECT_TIMEOUT` const remains (worker.rs:21,186).
- protocol.rs `url()` host clone — fixed: host is pushed by reference (protocol.rs:~96-103).
- worker.rs context after failed query — fixed: `report_context` now runs on the failure path too (worker.rs:300-313).

No new defects from the fixes.

VERDICT: accept

KANBAN-DONE Q-21
