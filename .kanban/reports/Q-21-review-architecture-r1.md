# Q-21 review — architecture (r1)

Scope checked: `git diff build...HEAD` (9980a69). Files: `src/kv/protocol.rs`, `src/kv/worker.rs`, `src/kv/mod.rs` (+2 `pub mod`, as architecture.md:211), `src/db/protocol.rs` (+`KeysScanned`, `ScanFailed`), `tests/live_redis.rs`, `src/ui/session.rs` (two arms added to an exhaustive match: forced by the new variants, accepted). No `Cargo.toml`/`lib.rs` change. Public signatures match architecture.md:931-943. Threads: own `std::thread`, `std::sync::mpsc`, only shared state is the `cancel` flag. `cargo fmt --check`, `clippy -D warnings`, `cargo test` green.

## Findings

- `src/kv/worker.rs:298-299` — a failed or cancelled query returns `QueryFailed` without `report_context`. Script `SELECT 3` + `BADCMD` (or `SELECT 3` + a read-only refusal, or a cancel after the `SELECT`) leaves the session in db 3 while the UI still holds `DbKey { database: "0" }`: the next query, the key tree scan and history/favorites run against a database other than the one shown. `db::worker::query` reports context for every `Ended::Reported`, failed queries included (`src/db/worker.rs:371-374`); the Redis twin should match. Fix: send `QueryFailed`, then `report_context(open, uplink)`. Add a live test: `SELECT 1\nNOSUCHCMD` → `QueryFailed` then `ContextChanged(database: "1")`.
- `src/kv/worker.rs:49,63,114` — `connect_timeout` is threaded through `run` and `handle`, but `spawn` always passes `CONNECT_TIMEOUT` and no test calls `run` directly. Use the constant in `connect`. In `db::worker` the parameter exists because the reconnect-after-cancel needs it; here nothing does.

VERDICT: rework
KANBAN-DONE Q-21
