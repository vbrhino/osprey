# N-10 — implement r2

Branch `kanban/N-10`, commit `78699b6` "N-10: review round 1: immediate migration transaction, tested
default path and table keys" (r1 work is `ea1d5c3`). Only `src/store/db.rs` touched (+166/−64).

## Findings addressed

| review | finding | what r2 does |
|---|---|---|
| test-coverage 1 | AC1 (default path, `NoDataDir`) untested | private `project_dirs()` (`ProjectDirs::from("", "", "mssql-ui")`) + `default_path(Option<ProjectDirs>)`; `open_default` is now a one-line wrapper. New test asserts the parent directory is named `mssql-ui`, the file is `store.sqlite3`, and `None` → `StoreError::NoDataDir`. Mutation `ProjectDirs::from("", "", "mssql")` now fails that test (verified). |
| test-coverage 2 | history test only varied `sql` | `history_holds_one_entry_per_server_database_and_sql` inserts the same `sql` on another database and on another server (both ok), the same triple again (err) and asserts the error contains `UNIQUE constraint failed`. Mutation `UNIQUE (server_name, sql)` fails it (verified). |
| test-coverage 3 | `favorite_tables` columns/PK and `profiles."database"` untested | new `favorite_tables_keys_a_table_by_server_database_schema_and_name`: same table in another schema and another database ok, the same four values twice err (`UNIQUE constraint failed`). Mutation `PRIMARY KEY (server_name, database, name)` fails it (verified). The reopen test now inserts `profiles` with `"database"` = `Some("master")` and `None` and reads both back after the reopen. |
| architecture 1 | `user_version` read outside the transaction, deferred transaction → two processes can both run migration 1 | `migrate` uses `transaction_with_behavior(TransactionBehavior::Immediate)` and re-reads the version inside that write transaction (`stopped_at` helper). New test `a_second_opener_waits_for_a_migration_another_process_is_running`: another connection holds `BEGIN IMMEDIATE` and runs `MIGRATIONS[0]` while a thread calls `Store::open` on the same fresh file; the opener ends at `user_version = 1`. |
| code-guidelines 1 | doubled `store:` and no versions in the newer-store error | message is now `written by a newer mssql-ui: schema {done}, this build knows {n}` → prints `store: written by a newer mssql-ui: schema 99, this build knows 1`; the test asserts that exact string. |
| code-guidelines 2 | two `if`s comparing with `MIGRATIONS.len()` | one `match done.cmp(&MIGRATIONS.len())` with `Greater`/`Equal`/`Less` arms in `stopped_at`. |
| code-guidelines 3 | two-line test comments | every test comment is one line. |
| code-guidelines 4 | lossy `-wal`/`-shm` sibling names in `TempPath::clean` | `OsString::push(suffix)` instead of `format!(..display()..)`. |

Supporting change: `configure`/`migrate` take `&mut Connection` (needed for
`transaction_with_behavior`). `conn()` is still used inside `open` (the WAL pragma), so it stays
`pub(crate)` per architecture.md with no dead code and no `#[allow]`.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: `cargo fmt --check` clean, clippy no warnings, `cargo test -q` → **128 passed / 0 failed / 2
ignored** (lib), 6 ignored (`tests/live.rs`), 2 passed (bench example). `store::db` now has 9 tests,
run 3× in a row without flakiness; no `mssql-ui-store-*` files left in `/tmp`.

Mutation checks in this round (each reverted): narrowed `UNIQUE` → history test fails; narrowed
`favorite_tables` PK → favorite test fails; wrong app name in `project_dirs` → default-path test fails;
removed `create_dir_all` → missing-directory test fails.

## Open / for the reviewers

- The newer-store message no longer matches the brief's literal string `"store was written by a newer
  mssql-ui"` (it keeps the phrase, drops the duplicated `store:`, adds both versions) — the
  code-guidelines finding asked for this; the overseer should confirm.
- Side observation from the concurrency test: `PRAGMA journal_mode=WAL` is **not** covered by
  `busy_timeout` — it returns `SQLITE_BUSY` immediately while another connection holds a write lock on
  a file that is still in rollback-journal mode. `open` sets WAL before taking any lock, so the first
  opener wins that race in practice, but a second process can in principle fail with "database is
  locked" in that window. Not fixed here (out of the card's scope); worth a line in N-19's start-up
  error handling.
- The concurrency test can only false-pass (if the two openers never overlap), never false-fail; it
  adds ~0.3 s to the suite. The counter-mutation (back to a deferred transaction) was refused by the
  local command arbiter, so its sensitivity to the old behaviour is argued from the failing first
  probe, not mutation-proven.
- `open_default` is still not exercised end-to-end: a test would create the real
  `~/Library/Application Support/mssql-ui/`. Its two parts — the `ProjectDirs` identity and the file
  name — are now covered through `project_dirs`/`default_path`, and everything after the path through
  `open`.

KANBAN-DONE N-10
