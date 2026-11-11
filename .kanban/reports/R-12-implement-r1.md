# R-12 implement r1

## Changed
- `src/ui/link.rs`: `Unsupported`; `Backend::{kind, events, cancel_flag, connect, execute, disconnect, shutdown}`; `Link::{events, cancel_flag, kind}` delegate.
- `src/ui/app/connection.rs`: `open_connection` (no match; calls `Backend::connect`), `disconnect_link` (verb), `send_to`/`send_kv` fail the tab via `fail_unsupported` ("<what> is not available on <Kind::display>") instead of `misrouted` (deleted), new `connect_failed`, `thread_stopped`/`fail_link`.
- `src/ui/app/run.rs`: `send_run` uses `Backend::execute`.
- `src/ui/app.rs`: `on_exit` uses `Backend::shutdown`; unused imports dropped.
- `src/ui/app/tests/mod.rs`: imports only. `tests/redis.rs`: new test `a_plan_sent_to_a_redis_connection_fails_the_tab`; two Redis bad-index tests adjusted (see below).

## Verification
`cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q` with `CARGO_TARGET_DIR` set to a private dir: all green (909 passed, 0 failed).
The earlier explorer scroll failures were not flakes: `.cargo/config.toml` points every worktree at the shared target dir `~/.cache/mssql-ui-target`, so the test binary was built from another worktree's `explorer.rs` (panics at lines this tree does not have). Fix: run the verification with a private `CARGO_TARGET_DIR`.
`grep -rn misrouted src`: empty.

## Deviations / open
- `Backend::execute` returns `bool` (false = thread stopped) instead of `()`, to keep the "connection thread stopped" tab behaviour (tested in tabs.rs).
- `Backend::connect` returns the engine's bad-config text as `Err(Unsupported(message))` (Result type fixed by the architecture); the app turns it into the same ConnectFailed handling (status + tree line, link closed). A Redis thread is now spawned before validation and dropped on failure, so `a_bad_database_index_is_said_in_the_tree` no longer asserts "no thread" (asserts nothing was sent) and `a_fixed_profile_stops_complaining_in_the_tree` drains the stale fake thread. A bad index on an already-open profile no longer re-validates.
- `send_to`/`send_kv` stay (tests and many callers use them); they still match on `Backend`, outside the four listed functions.

KANBAN-DONE R-12
