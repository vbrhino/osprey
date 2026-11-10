# P-05 review — test-coverage, round 4

Scope: the r3 finding against `c20ad92..fb12ea3` (`tests/live.rs` only). `cargo fmt --check`, clippy (`-D warnings`) and `cargo test -q` are green: 276 unit tests pass and 30 live tests compile (ignored, not run).

## r3 finding

| r3 finding | Status |
|---|---|
| Two cancel tests share `LIVE_LOGIN` and collide when libtest runs them in parallel | **Fixed.** `LIVE_LOGIN` is gone. `scratch_login` and `drop_scratch_login` now take the login name. `a_cancel_whose_connection_cannot_reopen_reports_disconnected` uses `mssql_ui_live_cancel_disconnect` (`tests/live.rs:25`, `:902–938`). `a_reconnect_that_cannot_move_back_…` uses `mssql_ui_live_cancel_context` (`:27`, `:948–1018`). Neither test drops, disables, creates users for or denies connect to the other's login. |

## New defects from the fix

None.
- The rename is mechanical. Every SQL string, setup step, assertion message and cleanup call in each test uses that test's own constant, so no stale reference to the other login is left.
- `DENY CONNECT` targets only `CANCEL_CONTEXT_LOGIN`'s database user, so the other tests that use `LIVE_DATABASE` are not affected.
- `create_live_database` is idempotent (`IF DB_ID(...) IS NULL`) and did not change this round.

VERDICT: accept
KANBAN-DONE P-05
