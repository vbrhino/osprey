# Q-21 review — code-guidelines (r1)

Ran: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` — all clean. No `#[allow]`, no dead code found.

Findings (all minor, none blocking):

- src/kv/worker.rs:58-64,72 — `run`/`handle` thread a `connect_timeout` parameter, but `spawn` is the only caller and always passes `CONNECT_TIMEOUT`; no test varies it. Needless indirection; use the const in `connect`.
- src/kv/protocol.rs:90-94 — `url()` clones `self.host` just to build the string; `Cow`/direct `write!` branches avoid the allocation. Cold path, taste only.
- src/kv/worker.rs:298-300 — after a `SELECT` that succeeded and a later line that fails, `report_context` is not called, so the UI's context stays on the old db although the session moved. Not a style issue; consider calling `report_context` on the failure path too (functional, flagged for the behaviour reviewers).

VERDICT: accept

KANBAN-DONE Q-21
