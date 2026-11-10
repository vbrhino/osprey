# N-10 review — test-coverage, round 2

Checked: `git diff build...HEAD` (src/store/db.rs), focus on 78699b6. `cargo fmt --check`, `clippy -D warnings` clean; `cargo test --lib store::` 9/9 pass, 5 runs in a row, no flakes.

All three round-1 findings are fixed. Each one now has a test that fails if that behaviour breaks.

- AC1: `default_path` is tested for `None` → `NoDataDir`, for the `mssql-ui` dir and for the `store.sqlite3` file name.
- History key: varying server and database, and asserting `UNIQUE constraint failed`, catches a key narrower than `(server_name, database, sql)`.
- `favorite_tables` key and `profiles."database"` (both Some and NULL survive a reopen) are covered.
- New race test (`:402`): with the old deferred transaction, the second opener waits on CREATE TABLE and then fails with "table already exists". With the inner `stopped_at` re-check removed, it runs migration 1 again and fails the same way. Both regressions are caught. If the 300 ms sleep loses the race, the test passes without exercising the wait. That cannot give a false failure.

## Findings (non-blocking)

1. `src/store/db.rs:315` — `star` fixes `server_name = 'example.test'`, so a `favorite_tables` key without `server_name` still passes. Round 1 found the same gap in history. Fix: add one `star` on another server with the same database/schema/name and assert it is ok. This matters because two servers with a same-named table in the same database name could not both be starred.
2. `src/store/db.rs:209` — the test checks the parent dir name, not that it is `data_dir()`. Using `config_dir()` still passes on Linux (`~/.config/mssql-ui`). Low risk. Asserting `path.parent() == project_dirs().unwrap().data_dir()` would close it.

VERDICT: accept
KANBAN-DONE N-10
