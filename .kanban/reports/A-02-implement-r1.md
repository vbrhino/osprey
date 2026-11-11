# A-02 implement r1

## Changed
- `src/conn/config.rs`: `to_tiberius` sets `command_timeout(None)` (tiberius 0.13 defaults to 30 s). Unit test `to_tiberius_sets_no_command_timeout`.
- `src/db/worker.rs`:
  - `loses_connection(&tiberius::Error)`: `Io` / `Protocol` / `Tls` → client out of step. `Server` errors keep the connection.
  - `execute` tracks `lost` on BEGIN, plan-on, batch, plan-off and rollback errors; a lost query skips plan-off and rollback, reports `QueryFailed { "<error>; the connection was lost" }`, returns new `Ended::Lost`.
  - `query`: `Ended::Lost` drops the client (socket closed; server rolls back the backstop transaction) and sends `Disconnected`. Next run answers `not connected`.
- `tests/live.rs`:
  - `a_query_longer_than_thirty_seconds_returns_every_set`: `SELECT 1 AS one WAITFOR DELAY '00:00:40' SELECT 2 AS two` on a writable profile → both sets, `QueryDone`.
  - `a_protocol_error_drops_the_connection_and_reports_disconnected`: local TCP proxy in front of the server injects a complete TDS packet with an invalid type mid-WAITFOR → `QueryFailed` ending "the connection was lost", then `Disconnected`, next run `not connected`. Verified to fail against the pre-fix worker (driver error surfaces as `Io` wrapping the protocol error).

No public items added; no Cargo.toml change.

## Verification
- `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` → green (1043 lib tests + integration crates, 0 failed).
- `cargo test --test live -- --ignored --test-threads=1` (127.0.0.1:14330) → 49 passed, 0 failed.

## Open
- Explore / Definition / LoadCatalog / Health / UseDatabase still keep the client after an Io/Protocol error: their helpers return `String` errors (outside boundaries). With no command timeout the driver no longer poisons on its own; a broken socket there surfaces on the next Execute, which then drops it.
- `.kanban/architecture.md` line "Cancel / timeouts are deferred" not touched (outside boundaries); overseer may add that the app sets no command timeout.

KANBAN-DONE A-02
