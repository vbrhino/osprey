# N-10 review — test-coverage, round 1

Checked: `git diff build...HEAD` (src/store/db.rs). `cargo fmt --check`, `clippy -D warnings` clean; `cargo test --lib store::` 6/6 pass.

## Findings

1. `src/store/db.rs:72-75` — AC1 has no test at all: neither the path (`ProjectDirs::from("", "", "mssql-ui")` → `data_dir()/store.sqlite3`) nor the `NoDataDir` branch. A wrong app name, qualifier or file name (e.g. `store.db`) ships green and silently opens a fresh store elsewhere, i.e. the user "loses" every profile after an upgrade. Fix: split the pure part out, e.g. `fn default_path(dirs: Option<ProjectDirs>) -> Result<PathBuf, StoreError>`, and test `None` → `NoDataDir` and `Some(..)` → path ends in `mssql-ui…/store.sqlite3` (assert the file name and that the parent is the `ProjectDirs` data dir), leaving `open_default` a one-line wrapper.

2. `src/store/db.rs:255-279` (`history_holds_one_entry_per_database_and_sql_and_indexes_by_last_run`) — only `sql` varies; `server_name` and `database` are fixed. `UNIQUE (sql)` or `UNIQUE (server_name, sql)` instead of the AC's `(server_name, database, sql)` passes this test, yet would make the same query on a second database or server fail to record (N-13's upsert would bump the wrong entry). Fix: add inserts with the same `sql` on another `database` and on another `server_name`, both `is_ok()`. Also assert the duplicate's error is a UNIQUE constraint violation (`rusqlite::ErrorCode::ConstraintViolation` / message contains `UNIQUE`), not just `is_err()`.

3. `src/store/db.rs:220-244` (`migration_one_creates_the_three_tables_and_records_version_one`) — `favorite_tables` is checked by name only: its columns and its four-column primary key (architecture.md "Key: all four") are untested by anything; `profiles."database"` likewise is never touched by a test. A migration that drops a column or keys `favorite_tables` on `name` alone passes. Fix: one insert into `favorite_tables` plus a duplicate (err) and a same-name-other-schema row (ok); include `"database"` in the profiles insert of the reopen test.

No test found that catches nothing; the pragma, reopen, newer-version and missing-directory tests each fail on a plausible regression (dropped pragma, re-run migration / wrong file, removed version guard, removed `create_dir_all`).

VERDICT: rework
KANBAN-DONE N-10
