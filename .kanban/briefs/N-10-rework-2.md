# N-10 — Store: open the SQLite file and create the schema

You implement card N-10 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/N-10-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Implement `src/store/db.rs` exactly as in `.kanban/architecture.md` (section **Local store**).

## Constraints
- Migrations: a `const MIGRATIONS: &[&str]` of SQL scripts; run every script past `user_version` in one
  transaction (`execute_batch`), then `PRAGMA user_version = n`.
- Column types: `INTEGER` for ids, ports, flags (0/1) and unix-ms times; `TEXT` otherwise; `database` in
  `profiles` nullable. `profiles.id INTEGER PRIMARY KEY`.
- A newer `user_version` → `StoreError::Io(std::io::Error::other("store was written by a newer mssql-ui"))`.
- Tests on a temp file under `std::env::temp_dir()` with a unique name, removed at the end.

## Pointers
- rusqlite: `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/rusqlite-0.41.1/src/` (`Connection::open`, `pragma_update`, `query_row`).
- directories: `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/directories-6.0.0/src/`.

## Boundaries
Only `src/store/db.rs`.

## Acceptance criteria
- [ ] `open_default` uses `directories::ProjectDirs::from("", "", "mssql-ui")` → `data_dir()/store.sqlite3`, creating the directory; no data dir → `NoDataDir`
- [ ] opening sets `journal_mode=WAL` (file only), `foreign_keys=ON`, `busy_timeout` 2 s
- [ ] migration 1 creates the three tables of `architecture.md` (`profiles`, `history` with the unique key and an index on `(server_name, database, last_run)`, `favorite_tables`) and sets `user_version = 1`
- [ ] opening an existing store does not re-run a migration (data survives a reopen of the same file)
- [ ] a store with a `user_version` newer than this build knows is refused with a clear error, not silently used

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.
- Never put a real hostname, user or password in code or tests: use `example.test`, `sa`, `secret`.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).
Never connect to a server on port 1433: on this machine it is a tunnel to a client's server.


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
# N-10 review — test-coverage, round 1

Checked: `git diff build...HEAD` (src/store/db.rs). `cargo fmt --check`, `clippy -D warnings` clean; `cargo test --lib store::` 6/6 pass.

## Findings

1. `src/store/db.rs:72-75` — AC1 has no test at all: neither the path (`ProjectDirs::from("", "", "mssql-ui")` → `data_dir()/store.sqlite3`) nor the `NoDataDir` branch. A wrong app name, qualifier or file name (e.g. `store.db`) ships green and silently opens a fresh store elsewhere, i.e. the user "loses" every profile after an upgrade. Fix: split the pure part out, e.g. `fn default_path(dirs: Option<ProjectDirs>) -> Result<PathBuf, StoreError>`, and test `None` → `NoDataDir` and `Some(..)` → path ends in `mssql-ui…/store.sqlite3` (assert the file name and that the parent is the `ProjectDirs` data dir), leaving `open_default` a one-line wrapper.

2. `src/store/db.rs:255-279` (`history_holds_one_entry_per_database_and_sql_and_indexes_by_last_run`) — only `sql` varies; `server_name` and `database` are fixed. `UNIQUE (sql)` or `UNIQUE (server_name, sql)` instead of the AC's `(server_name, database, sql)` passes this test, yet would make the same query on a second database or server fail to record (N-13's upsert would bump the wrong entry). Fix: add inserts with the same `sql` on another `database` and on another `server_name`, both `is_ok()`. Also assert the duplicate's error is a UNIQUE constraint violation (`rusqlite::ErrorCode::ConstraintViolation` / message contains `UNIQUE`), not just `is_err()`.

3. `src/store/db.rs:220-244` (`migration_one_creates_the_three_tables_and_records_version_one`) — `favorite_tables` is checked by name only: its columns and its four-column primary key (architecture.md "Key: all four") are untested by anything; `profiles."database"` likewise is never touched by a test. A migration that drops a column or keys `favorite_tables` on `name` alone passes. Fix: one insert into `favorite_tables` plus a duplicate (err) and a same-name-other-schema row (ok); include `"database"` in the profiles insert of the reopen test.

No test found that catches nothing; the pragma, reopen, newer-version and missing-directory tests each fail on a plausible regression (dropped pragma, re-run migration / wrong file, removed version guard, removed `create_dir_all`).



