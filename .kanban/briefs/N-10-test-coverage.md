# Review brief N-10 — facet: test-coverage

You review ONE facet of card N-10. You do not fix anything; you do not commit.

## The card
## Story

As the app, I want one local SQLite file with a versioned schema, so that profiles, history and favorites survive restarts and later cards can add tables safely.

## Scope

- `src/store/db.rs`: `StoreError`, `Store`, `open_default`, `open`, `open_in_memory`, `conn`, migrations, tests

## Out of scope

- queries on the tables (N-11, N-13, N-14)

## Acceptance criteria

- [ ] `open_default` uses `directories::ProjectDirs::from("", "", "mssql-ui")` → `data_dir()/store.sqlite3`, creating the directory; no data dir → `NoDataDir`
- [ ] opening sets `journal_mode=WAL` (file only), `foreign_keys=ON`, `busy_timeout` 2 s
- [ ] migration 1 creates the three tables of `architecture.md` (`profiles`, `history` with the unique key and an index on `(server_name, database, last_run)`, `favorite_tables`) and sets `user_version = 1`
- [ ] opening an existing store does not re-run a migration (data survives a reopen of the same file)
- [ ] a store with a `user_version` newer than this build knows is refused with a clear error, not silently used


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# N-10 review — test-coverage, round 1

Checked: `git diff build...HEAD` (src/store/db.rs). `cargo fmt --check`, `clippy -D warnings` clean; `cargo test --lib store::` 6/6 pass.

## Findings

1. `src/store/db.rs:72-75` — AC1 has no test at all: neither the path (`ProjectDirs::from("", "", "mssql-ui")` → `data_dir()/store.sqlite3`) nor the `NoDataDir` branch. A wrong app name, qualifier or file name (e.g. `store.db`) ships green and silently opens a fresh store elsewhere, i.e. the user "loses" every profile after an upgrade. Fix: split the pure part out, e.g. `fn default_path(dirs: Option<ProjectDirs>) -> Result<PathBuf, StoreError>`, and test `None` → `NoDataDir` and `Some(..)` → path ends in `mssql-ui…/store.sqlite3` (assert the file name and that the parent is the `ProjectDirs` data dir), leaving `open_default` a one-line wrapper.

2. `src/store/db.rs:255-279` (`history_holds_one_entry_per_database_and_sql_and_indexes_by_last_run`) — only `sql` varies; `server_name` and `database` are fixed. `UNIQUE (sql)` or `UNIQUE (server_name, sql)` instead of the AC's `(server_name, database, sql)` passes this test, yet would make the same query on a second database or server fail to record (N-13's upsert would bump the wrong entry). Fix: add inserts with the same `sql` on another `database` and on another `server_name`, both `is_ok()`. Also assert the duplicate's error is a UNIQUE constraint violation (`rusqlite::ErrorCode::ConstraintViolation` / message contains `UNIQUE`), not just `is_err()`.

3. `src/store/db.rs:220-244` (`migration_one_creates_the_three_tables_and_records_version_one`) — `favorite_tables` is checked by name only: its columns and its four-column primary key (architecture.md "Key: all four") are untested by anything; `profiles."database"` likewise is never touched by a test. A migration that drops a column or keys `favorite_tables` on `name` alone passes. Fix: one insert into `favorite_tables` plus a duplicate (err) and a same-name-other-schema row (ok); include `"database"` in the profiles insert of the reopen test.

No test found that catches nothing; the pragma, reopen, newer-version and missing-directory tests each fail on a plausible regression (dropped pragma, re-run migration / wrong file, removed version guard, removed `create_dir_all`).

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
