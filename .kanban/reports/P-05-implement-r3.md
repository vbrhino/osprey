# P-05 implement report (round 3)

Round-2 verdicts: code-guidelines **accept** (no new defects), test-coverage **rework** — one
finding left: the positive half of AC 4's "then `ContextChanged` if the key differs from before".

## Changed

**`tests/live.rs`** (only file touched; the code needed no change)

- New live test `a_reconnect_that_cannot_move_back_reports_the_database_it_landed_in`, built on the
  setup the review suggested:
  - `create_live_database(&keeper)` + scratch login `mssql_ui_live_cancel` + a user for it in
    `mssql_ui_live`;
  - a connection as that login moves into `mssql_ui_live` and starts
    `WAITFOR DELAY '00:00:30'; SELECT 1`;
  - from the `sa` connection, `USE [mssql_ui_live]; DENY CONNECT TO [mssql_ui_live_cancel]` — the
    open session is left alone, it is the reconnect's `USE` that is shut out;
  - cancel: `QueryFailed("cancelled")`, then `ContextChanged(key)` with
    `key.database != mssql_ui_live` — the order and the fact that it is sent at all;
  - a following `SELECT DB_NAME()` shows the connection really is elsewhere, so the DENY is proven
    to have taken effect and the test cannot pass for the wrong reason;
  - user and login dropped again at the end (and re-dropped in setup).
- Helpers `scratch_login(keeper)` / `drop_scratch_login(keeper)`; the r2 failed-reconnect test now
  uses them instead of its inline `CREATE LOGIN` loop.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy no findings; `276 passed; 0 failed; 3 ignored` (unit), `30 ignored` live tests
(compile; not run — the overseer runs them with `MSSQL_TEST_HOST/PORT/PASSWORD`), examples
`2 passed`.

Committed on this branch: `c20ad92 P-05: live test for the context a reconnect reports when it
cannot move back` (not pushed).

## Left open

- **Build-cache collision across worktrees — the overseer should know.** `.cargo/config.toml` points
  every worktree of this repo at one `target-dir` (`/Users/rhino/.cache/mssql-ui-target`). At the
  start of this round `cargo test` reported `290 passed; 3 ignored` — that was **another worktree's
  test binary** (293 tests, none of them mine): cargo judged the shared artifact fresh and did not
  rebuild. `cargo clean -p mssql-ui` (then the command above) gives the honest numbers in this
  report. Any verify log taken from the shared dir without a forced rebuild can be a foreign
  crate's; consider a per-worktree `target-dir`, or a `cargo clean -p mssql-ui` before each verify.
- **One assumption in the new live test:** that `DENY CONNECT` to a database user leaves an existing
  session running and only blocks the next entry into that database. If the server evicts the
  session instead, the test fails loudly with the events it got (a server error where `cancelled`
  was expected), not silently.
- **`Explain` does not clear the cancel flag** — still the P-04 placeholder; architecture.md:50 wants
  it cleared there too, so P-06 does it with the plans.
- **`.kanban/architecture.md:58`** ("Cancel / timeouts are deferred (tiberius has no attention
  signal)") still contradicts lines 45-50 and this card; out of this card's file scope, so the
  overseer's edit.
- Nothing in the UI sets `cancel` or `allow_write` yet — P-10.

KANBAN-DONE P-05
