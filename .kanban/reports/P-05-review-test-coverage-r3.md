# P-05 review — test-coverage, round 3

Scope: the r2 finding against `2a6cea7..c20ad92` (`tests/live.rs` only). `cargo fmt --check`, clippy and `cargo test -q` are green: 276 unit tests pass and 30 live tests compile but have not been run. `--list` shows 30 live tests, so this is the worktree's own binary and not a stale one from the shared target dir.

## r2 finding

| r2 finding | Status |
|---|---|
| `ContextChanged` when the key differs after a reconnect is untested | **Fixed.** `a_reconnect_that_cannot_move_back_reports_the_database_it_landed_in` uses `DENY CONNECT` on `LIVE_DATABASE` while the query runs, so the reconnect's `USE` fails. It asserts `QueryFailed("cancelled")`, then `ContextChanged(key)` with `key.database != LIVE_DATABASE`, then checks `DB_NAME()`. It fails if `ContextChanged` is skipped (the `recv_timeout` unwrap panics) or if it comes before `QueryFailed` (the next event is missing). The `DB_NAME()` check stops it from passing when the `DENY` did not take effect. |

## New defect from the fix

- `tests/live.rs:25`, `:270–302`, `:896–931`, `:937–1009`: **two live tests now share the scratch login `LIVE_LOGIN` and run in parallel.**
  - The documented command is `cargo test --test live -- --ignored`, and libtest runs tests on several threads by default. Neither the module doc nor `.cargo/config.toml` sets `--test-threads=1` or serializes these tests.
  - `a_cancel_whose_connection_cannot_reopen_reports_disconnected` and the new `a_reconnect_that_cannot_move_back_…` both start by dropping and re-creating `mssql_ui_live_cancel`, and both connect as it.
  - The first test also runs `ALTER LOGIN … DISABLE`. Whichever test sets up second drops the other's login, or fails on `DROP LOGIN` because that login is still logged in. A `DISABLE` that lands before the other test connects makes that connect fail.
  - Result: the cancel tests fail intermittently on a full live run. A test flagged as flaky stops being trusted, and both this test and the AC 5 test stop guarding anything.
  - Before this round, only one test used the login. The fix is what made the collision possible.
  - Fix: give each test its own login (pass the name to `scratch_login` / `drop_scratch_login`, e.g. `…_cancel_disconnect` and `…_cancel_context`). Alternatively, serialize the two tests with a shared `static Mutex<()>` lock.

VERDICT: rework
KANBAN-DONE P-05
