# N-08 — implement r2

Rework round after the r1 reviews (test-coverage: rework; architecture and code-guidelines: accept
with findings). All findings from the three facets are addressed below.

## Changed files

- `src/db/worker.rs`
  - `execute` (architecture + code-guidelines finding): a failing rollback is no longer swallowed
    when a batch already failed — the message becomes
    `"<batch error>; the rollback failed too: <rollback error>"`, so the user is told the session may
    still hold an open transaction. Also replaces `failed.get_or_insert(error.to_string())` with the
    match, which no longer allocates a string it then throws away.
  - `handle` / `Command::Connect` (code-guidelines finding): `let read_only = cfg.read_only;`
    dropped, the field is read at the `Connection { .. }` literal.
  - `context(client) -> Result<DbKey, String>` kept as the brief fixes that signature ("Context query
    in one private `async fn context(client) -> Result<DbKey, String>`"). The code-guidelines facet
    would prefer `Option<DbKey>`; the brief's signature wins, the error is only built on the failure
    path and the brief also fixes that a failing context query sends nothing.

- `tests/live.rs`
  - finding 1 (test wrong, would fail live): `a_read_only_connection_reads_its_rows_inside_a_transaction_it_undoes`
    → renamed `…_inside_a_transaction_it_closes`; both `@@TRANCOUNT` reads now assert `1` (every
    read-only `Execute` opens its own transaction). A rollback missing after the query before it
    shows `2`, which is what the test now catches.
  - finding 2 (no test for the rollback after a failed batch): new
    `the_rollback_runs_after_a_batch_that_failed` — read-only worker, gate-allowed failing script
    `SELECT CAST('x' AS int)` → `QueryFailed` with the server's "Conversion failed"; the next
    `SELECT @@TRANCOUNT` must read `1`, not `2`.
  - finding 3 (second half caught no bug — the rollback would drop `#written` either way): replaced
    with a witness no rollback can undo. The refused script is now
    `SELECT 1 AS x INTO #written GO SET LOCK_TIMEOUT 5000` — the second batch is allowed on its own,
    so if any part of a refused script reached the server, `SELECT @@LOCK_TIMEOUT` answers `5000`.
    Asserted `!= Some("5000")` (the default is `-1`; the assertion does not depend on that default).
  - finding 4 (`UseDatabase` quoting untested): new
    `use_database_quotes_a_name_that_would_end_the_use_statement` — `UseDatabase("tempdb; SELECT 1 --")`
    must answer `UseFailed` with exactly that name and leave `DB_NAME()` unchanged. Sent unquoted,
    `USE tempdb` succeeds and the answer is `ContextChanged{tempdb}`, so the test fails on that
    regression.
  - finding 5 (`master` hard-coded): `use_database_reports_a_database_it_cannot_open` reads
    `DB_NAME()` before the failed `USE` and asserts the same value afterwards.
  - helper added: `database_of(worker)` — the database the server says the connection is in.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All three green:

- `cargo fmt` — no changes left (working tree clean afterwards)
- `cargo clippy --all-targets -- -D warnings` — `Finished dev profile`, no warnings
- `cargo test -q` — unit: `147 passed; 0 failed; 2 ignored`; doc-tests `2 passed`; `tests/live.rs`
  `18 ignored` (6 existing + 12 from this card; live tests need `MSSQL_TEST_HOST/PORT/PASSWORD` — no
  server was contacted, nothing on port 1433)

## Commit

`c37685c N-08: review r1 — rollback error told, live tests that hold against a server`
(on top of `9d2e20f`, branch `kanban/N-08`, not pushed)

## Left open

- The 12 live tests are still unrun here — no server from this machine. The overseer runs them; the
  r1 findings 1 and 3 are exactly the kind that only show up against a server, so their replacements
  are reasoned from the server's documented behaviour (XACT_ABORT off by default, `@@TRANCOUNT`
  nesting, `LOCK_TIMEOUT` default `-1`) rather than observed.
- A failing `ROLLBACK` and a failing `BEGIN` still have no test: no script the gate allows can force
  either against a live server, and the worker has no seam to fake the client. Their message handling
  is now covered by reading the code only.
- `Command::Explore` still answers `ExploreFailed("not implemented")` — N-09.
- `Session::apply` still ignores `ContextChanged` (N-15); the app does not yet send `UseDatabase`.

KANBAN-DONE N-08
