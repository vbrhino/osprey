# Q-21 review — architecture (r3)

r2 had no findings. Delta `dfdea11..HEAD` touches only `src/kv/worker.rs` and `tests/live_redis.rs`, both in scope. No change to `Cargo.toml`, `lib.rs`, `mod.rs`, other modules or public signatures. `cargo fmt --check`, `clippy --all-targets -D warnings` and `cargo test` pass.

What changed: `server_version` (`src/kv/worker.rs:202-217`) now ends the connect with `ConnectFailed` only when the login itself is refused (`AuthenticationFailed`, `NOAUTH`, `WRONGPASS`, via `refused_login`). Any other `INFO` error, such as an ACL that denies `@dangerous`, still gives `Connected { server: "Redis" }`. It is one private helper and one constant, with no new abstraction, and it runs on the worker thread that owns the client. The threading rules and the event protocol are unchanged.

## Findings

None.

VERDICT: accept
KANBAN-DONE Q-21
