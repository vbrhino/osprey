# Y-04 implement r1

## Changed
- `src/conn/probe.rs` (new), `src/conn/mod.rs`: `test_connection(kind, cfg) -> Result<"Connected: <version>, <ms> ms", error>`, dispatching on `Kind`.
- `src/db/worker.rs`, `src/kv/worker.rs`, `src/es/worker.rs`: `pub(crate) fn test_connect(cfg)` per engine, reusing the existing connect code. SQL runs `SELECT @@VERSION` within the 10 s connect budget. Redis adds `PING` after the INFO version read. ES reads `GET /` for version and cluster name; `server_version` was split into `root` + `version_text`.
- `src/ui/profiles.rs`:
  - "Test connection" button, with a spinner while running and a green or error line under the buttons.
  - The test runs on its own thread.
  - Any edit, or closing the form, drops the result and the receiver.
  - Save and Test share `prepared()`. A test needs no name.
  - Added `pub(super)` helpers: `take_test_request`, `run_test`, `fail_test`. No new `pub` items.
- `src/ui/app/connection.rs`: `start_test` and `stored_password`. Typed password wins. Otherwise a saved profile uses the stored password (session store, then keychain/vault via `read_password`). `Auth::None` makes no store call.
- Tests: `src/ui/app/tests/test_connection.rs` (4 kittest tests on a local RESP stub), plus one `#[ignore]` live test each in `tests/live.rs`, `tests/live_redis.rs`, `tests/live_es.rs`.

## Verification
- `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (1515 unit tests pass).
- Live (ports 14330/16379/19200): all three `test_connection*` tests pass. SQL shows the version, and a wrong password gives "Login failed".

## Open
- ES uses its existing 30 s request timeout, not the 10 s connect budget.
- The "closing the form drops the result" test proves no crash and no leftover state. Nothing checks the receiver being dropped directly.

KANBAN-DONE Y-04
