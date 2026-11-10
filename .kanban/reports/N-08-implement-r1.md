# N-08 — implement r1

## Changed files

- `src/db/worker.rs`
  - connection state kept together: private `struct Connection { client, read_only, context:
    Option<DbKey> }` replaces the bare `Option<Client<..>>` in `run`/`handle`. No new public items.
  - `Command::Connect`: the previous connection is dropped before the attempt, so a failed connect
    leaves no client, no `read_only` and no context behind (criterion 1). On success: `Connected`
    first, then the context query → `ContextChanged` (criterion 5).
  - `Command::Execute`: order is not connected → `QueryFailed("not connected")`; connected → gate
    (`crate::sql::readonly::check_read_only`, before `split_batches`, nothing sent) → backstop.
  - `execute(connection, …)`: on a read-only connection `BEGIN TRANSACTION` (`drain`) before the
    batches, `IF @@TRANCOUNT > 0 ROLLBACK TRANSACTION` after them — also after a failed batch and
    after a batch that never ran because opening failed. `QueryDone`/`QueryFailed` are sent after the
    rollback; a failing rollback is reported as `QueryFailed` (the batch error wins when there is
    one). Not read-only: no gate, no transaction, same behaviour as before.
  - `drain(client, batch)`: private; runs a batch whose result the UI never sees, reading its stream
    to the end so the next query can be sent.
  - `context(client) -> Result<DbKey, String>` (private, one fn as the brief fixes) with
    `SELECT CAST(SERVERPROPERTY('ServerName') AS nvarchar(128)), DB_NAME()`; `text_of(row, at)`
    reads the two names. `report_context` re-reads it after `Connect`, every `Execute` and every
    `UseDatabase`, sends `ContextChanged` only when the key changed, and sends nothing when the
    context query fails (the old context stays).
  - `Command::UseDatabase`: runs `USE <quote_ident(db)>` (`quote_ident` from `crate::db::catalog`);
    failure → `UseFailed { database, message }` with the server's words; not connected → `UseFailed`
    with `not connected`. Then the context query again.
  - `Command::Disconnect`: clears client, `read_only` and context.
  - unit test added: `use_database_without_a_connection_names_the_database_it_could_not_switch`.
- `tests/live.rs`
  - helpers: `connect(config)` (consumes `Connected`), `connected(config)` (also consumes the
    `ContextChanged` every connect answers with — this is what keeps the existing live tests'
    `sequence(...)` assertions clean), `connected_worker()`, `read_only_worker()`,
    `skip_context(worker)`, `use_database(worker, db)`.
  - 10 new `#[ignore]` tests:
    - `a_read_only_connection_reads_its_rows_inside_a_transaction_it_undoes` — rows still come back;
      `@@TRANCOUNT` is 1 during the batches and 0 for the next query (BEGIN before, ROLLBACK after)
    - `a_read_only_connection_refuses_a_write_before_sending_it` — `SELECT 1 AS x INTO #written`
      answers only `failed` with the gate's text, and `#written` does not exist afterwards
    - `connecting_without_a_database_reports_master_as_its_context`
    - `a_use_in_a_script_reports_the_new_context` — `USE tempdb; SELECT DB_NAME()` → `tempdb` in the
      grid and `ContextChanged{tempdb}` after `QueryDone`
    - `the_same_database_is_reported_once` — no second `ContextChanged` for an unchanged query
    - `use_database_moves_the_connection_to_another_database`
    - `use_database_reports_a_database_it_cannot_open` — `UseFailed` names it, connection stays in `master`
    - `a_normal_connection_runs_its_writes_and_keeps_them` — no gate, and `#kept` survives into the
      next query (no backstop transaction)
    - `disconnecting_clears_the_read_only_of_the_connection_before_it`
    - `a_failed_connect_clears_the_connection_it_replaces` — after a failed connect to
      `example.test`, `Execute` answers `not connected`

No `Cargo.toml` change, no new dependency, no `#[allow(..)]`, no `unwrap()`/`expect()` outside tests,
no real host/user/password in code or tests.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All three green:

- `cargo fmt` — no changes left (working tree clean afterwards)
- `cargo clippy --all-targets -- -D warnings` — `Finished dev profile`, no warnings
- `cargo test -q` — unit: `147 passed; 0 failed; 2 ignored`; doc-tests `2 passed`; `tests/live.rs`
  `16 ignored` (6 existing + 10 new; live tests need `MSSQL_TEST_HOST/PORT/PASSWORD` — no server was
  contacted, nothing on port 1433)

## Commit

`9d2e20f N-08: read-only gate and rollback backstop, database context, USE` (branch `kanban/N-08`,
not pushed)

## Left open

- The 10 new live tests are unrun here (no server from this machine); the overseer runs them.
- A failing rollback is only covered by the code path, not by a live test: there is no allowed script
  that makes the rollback itself fail.
- `Command::Explore` still answers `ExploreFailed("not implemented")` — N-09.
- `Session::apply` still ignores `ContextChanged` (N-15) and the app does not yet send `UseDatabase`.

KANBAN-DONE N-08
