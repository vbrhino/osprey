# Q-21 review — test-coverage — round 4

Checks: fmt, clippy `-D warnings`, `cargo test -q` green (796 unit). Live on 16379 with env: 16/16 green.

## Round-3 findings

| # | Status |
|---|---|
| `NOAUTH` arm of `refused_login` untested | fixed: `a_missing_password_ends_the_connect` (tests/live_redis.rs:318). `user` and `password` both empty → `url()` has no login → no `AUTH` in the handshake → `INFO` gets `NOAUTH`; only `refused_login` turns that into `ConnectFailed`. With the arm gone the worker sends `Connected { server: "Redis" }` and the test panics (mutation run in implement-r4; my own mutation run was blocked by the sandbox, the reasoning above holds). Asserts `NOAUTH` in the message, so it is distinct from `a_wrong_password_ends_the_connect`. |
| tests/live_redis.rs:58 stale doc comment | fixed |

## Findings

None. The commit touches only `tests/live_redis.rs`; no new defect.

VERDICT: accept

KANBAN-DONE Q-21
