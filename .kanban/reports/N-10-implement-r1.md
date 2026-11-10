# N-10 — implement r1

Branch `kanban/N-10`, commit `ea1d5c3` "N-10: Store: open the SQLite file and create the schema".

## Changed files

- `src/store/db.rs` (only file touched, +332): `StoreError` (`Sql`/`Io`/`NoDataDir`), `Store` with
  `open_default` / `open` / `open_in_memory` / `pub(crate) conn`, `const MIGRATIONS: &[&str]` (one
  script: `profiles`, `history` + `UNIQUE (server_name, database, sql)` + index
  `history_by_database (server_name, database, last_run)`, `favorite_tables` with the four-column PK),
  `configure` (busy_timeout 2 s, `foreign_keys=ON`) and `migrate` (all scripts past `user_version` in
  one transaction, then `PRAGMA user_version = n`).
- `Cargo.toml`, `Cargo.lock`, other modules: untouched.

## Notes for the reviewers

- `open` creates the parent directory, so `open_default` is just the path; WAL is set in `open` only
  (an in-memory store cannot use it).
- Newer `user_version` → `StoreError::Io(io::Error::other("store was written by a newer mssql-ui"))`,
  checked before anything is run.
- `migrate` takes `&Connection` and uses `unchecked_transaction()` (rusqlite rolls back on drop), which
  is what lets `open`/`open_in_memory` call `configure(store.conn())`. That call is also the only
  in-crate use of `conn()`: with no sibling store module using it yet, an unused `pub(crate)` item
  fails `clippy --all-targets -D warnings` (dead_code), and `#[allow(..)]` is banned. No signature was
  changed — `conn()` stays `pub(crate)` as architecture.md fixes it.
- Schema has no `DEFAULT`s: N-11/N-13/N-14 must supply every column, and a missing one fails loudly.
  `database`, `user` and `schema` are double-quoted; `profiles.database` is the only nullable column;
  ids/ports/flags/times are `INTEGER`, the rest `TEXT`.
- `foreign_keys=ON` is set although migration 1 declares no foreign keys (acceptance criterion).

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: fmt no diff, clippy no warnings, `cargo test -q` → 125 passed / 0 failed / 2 ignored (lib),
6 ignored (`tests/live.rs`), 2 passed (example bench). New tests in `store::db::tests` (6):

| test | bug it catches |
|---|---|
| `opening_a_file_store_sets_wal_foreign_keys_and_the_busy_timeout` | pragmas are per connection: rollback journal + `SQLITE_BUSY` on a second writer |
| `migration_one_creates_the_three_tables_and_records_version_one` | a table lost from the script, or migrations re-run on every open |
| `history_holds_one_entry_per_database_and_sql_and_indexes_by_last_run` | no unique key → a re-run duplicates the query; index not on the three columns |
| `reopening_the_same_file_keeps_its_rows_and_skips_finished_migrations` | `user_version` not written → reopen dies on `CREATE TABLE` |
| `a_store_written_by_a_newer_build_is_refused` | a newer store silently rewritten in the old shape |
| `open_creates_a_missing_parent_directory` | first run: `SQLITE_CANTOPEN`, app starts without a store |

Mutation-checked: dropping the `UNIQUE` line, the WAL pragma, the newer-version check and the
`user_version` write each fails exactly the test named above.

Temp files: `std::env::temp_dir()/mssql-ui-store-<pid>-<tag>-<n>`, `-wal`/`-shm` and any created
directory removed on drop; nothing left in `/tmp` after the run.

## Open

- `open_default` has no test: it would create the real `~/Library/Application Support/mssql-ui/`
  during `cargo test`. Its body is the `ProjectDirs` lookup plus `data_dir()/store.sqlite3`; the
  directory creation and migration it relies on are covered by `open`.
- `NoDataDir` likewise untested (cannot be provoked on this platform).
- Nothing else on the board touched; no server connection was made.

KANBAN-DONE N-10
