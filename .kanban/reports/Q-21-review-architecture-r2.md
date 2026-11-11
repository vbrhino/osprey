# Q-21 review — architecture (r2)

Checked `git diff build...HEAD` again, with the r1→r2 delta at `9980a69..dfdea11`. The delta touches only `src/kv/protocol.rs`, `src/kv/worker.rs` and `tests/live_redis.rs`, all in scope. `cargo fmt --check`, `clippy -D warnings` and `cargo test` pass.

r1 findings:
- A failed or cancelled query now reports its context too: `QueryFailed`, then `report_context` (`src/kv/worker.rs:293-304`). This matches `db::worker`. The live test is `SELECT 1\nNOSUCHCMD` (`tests/live_redis.rs:520`). Fixed.
- The `connect_timeout` plumbing is gone and `connect` uses `CONNECT_TIMEOUT` directly. Fixed.

New in the delta: if the server answers `INFO server` with an error (no auth, wrong password, not allowed), the connect fails with `ConnectFailed`. Before, the UI got `Connected` for a session it could not use. This is correct and fits the protocol.

## Findings

None.

VERDICT: accept
KANBAN-DONE Q-21
