# P-05 implement report (round 4 — rework)

Round-3 verdicts left one finding (test-coverage r3): the two cancel tests that build a scratch login
shared `LIVE_LOGIN` (`mssql_ui_live_cancel`) and ran in parallel, so one test's
DROP/CREATE/`ALTER LOGIN … DISABLE` broke the other. Fixed, nothing else.

## Changed

**`tests/live.rs`** (only file touched; no source change)

- `LIVE_LOGIN` is gone: `CANCEL_DISCONNECT_LOGIN = "mssql_ui_live_cancel_disconnect"` for
  `a_cancel_whose_connection_cannot_reopen_reports_disconnected`, `CANCEL_CONTEXT_LOGIN =
  "mssql_ui_live_cancel_context"` for
  `a_reconnect_that_cannot_move_back_reports_the_database_it_landed_in`.
- `scratch_login(keeper, login)` / `drop_scratch_login(keeper, login)` now take the login name, so
  each test owns its own; the login name is a parameter, which keeps the two from drifting back onto
  one name.
- All `CREATE LOGIN` / `DROP LOGIN` / `ALTER LOGIN … DISABLE` / `CREATE USER … FOR LOGIN` /
  `DENY CONNECT TO` statements and their assertion messages follow the test's own login.
- No serialization, no `--test-threads=1`, no new helper: the tests stay parallel.

Committed on this branch: `fb12ea3 P-05: each cancel test owns its scratch login, so the live suite
can run them in parallel` (not pushed).

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy no findings; unit `276 passed; 0 failed; 3 ignored`; live suite `30 ignored` (compile);
examples `2 passed`.

Live suite, twice in a row, against the local container (never localhost:1433):

```
MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD=… cargo test --test live -- --ignored
```

- run 1: `test result: ok. 30 passed; 0 failed` (1.05 s)
- run 2: `test result: ok. 30 passed; 0 failed` (0.93 s)

## Left open

- **The shared `target-dir` lies until you force a rebuild — the overseer should know.**
  `.cargo/config.toml` points every worktree at `/Users/rhino/.cache/mssql-ui-target`. My first live
  run here reported 6 failures (every cancel assertion plus the write override) — that was **another
  worktree's `mssql-ui` library**: cargo judged the artifact fresh and linked a worker without
  `allow_write` and without cancel into this worktree's test binary. `cargo clean -p mssql-ui` first,
  then the numbers above. Same trap r3 hit. A verify log from the shared dir without a forced rebuild
  can be a foreign crate's; a per-worktree `target-dir` would remove it.
- **Same class of race, not in this finding:** `create_live_database` is called by both
  `a_reconnect_that_cannot_move_back_reports_the_database_it_landed_in` and
  `a_database_shows_its_schemas_its_tables_and_their_columns_in_order`, in parallel, on one
  `IF DB_ID(…) IS NULL BEGIN EXEC('CREATE DATABASE …') END`. Two sessions can both read "missing" and
  one CREATE then fails. It passed both runs here; it is a latent flake of exactly the kind just
  fixed, one `ALTER …` away from biting. Out of this rework's scope, so not touched.
- **`Explain` does not clear the cancel flag** — still the P-04 placeholder; architecture.md:50 wants
  it cleared there too, so P-06 does it with the plans.
- **`.kanban/architecture.md:58`** ("Cancel / timeouts are deferred (tiberius has no attention
  signal)") still contradicts lines 45-50 and this card; outside this card's files, the overseer's
  edit.
- Nothing in the UI sets `cancel` or `allow_write` yet — P-10.

KANBAN-DONE P-05
