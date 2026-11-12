# F-02 — Diagnostics: locks, open transactions, waits, index usage, missing indexes

You implement card F-02 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/F-02-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Five bundled scripts on the F-01 library (section `DBA tools, diagnostics, editor and grid helpers` of `.kanban/architecture.md`).

## Constraints
- Test servers: SQL Server 127.0.0.1:14330 (sa), Redis 127.0.0.1:16379, Elasticsearch 127.0.0.1:19200 (elastic),
password `Local_Test_9!`. Never use port 1433 (a tunnel to a client's server), 6379 or 9200. Seed data:
`examples/seed_fixtures.rs` (demo_shop, shop:*, shop-*).
- Live and UAT runs: prefix `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!'` to `cargo test --test <live|live_redis|live_es|uat> -- --ignored --test-threads=1`.

## Working rules
- Commit after every step that compiles (`git add -A && git commit -m "<id>: <step>"`).
- Edit files with your edit/write tool, never with a long heredoc in bash.
- Build in this worktree's own `target/`; never set `CARGO_TARGET_DIR` to a shared dir.
- `src/ui/app.rs` holds the struct, constructors and `impl eframe::App`; methods go to `src/ui/app/*.rs` by
  concern, tests to `src/ui/app/tests/*.rs`.

## Boundaries
`diagnostics/mssql/*`, `tests/live.rs`.

## Acceptance criteria
- [ ] locks: grouped by session, resource type, object/index name, mode, status with a count (`sys.dm_tran_locks` × `sys.partitions`/`sys.objects`, `GROUP BY`); WAIT rows first
- [ ] open transactions: start time, age, log bytes, database, last statement, sleeping, `is_me` (`sys.dm_tran_session_transactions`, `sys.dm_tran_active_transactions`, `sys.dm_tran_database_transactions`) plus `log_reuse_wait_desc` per database
- [ ] waits: `sys.dm_os_wait_stats` without benign waits (a fixed exclusion list), `delta-key: wait_type`; missing indexes: improvement measure `avg_total_user_cost * avg_user_impact * (user_seeks + user_scans)`, a `create_index` column with equality, then inequality columns, then INCLUDE, plus the engine start time; index usage: left join from `sys.indexes`, `unused` when reads = 0 and updates > 0 except PK/unique
- [ ] each script passes the gate test and runs on 14330 with its columns (live test per script)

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
# F-02 review — test-coverage (r1)

Scope: `git diff build...HEAD`. Live tests are `#[ignore]` (need 14330); not run here, judged by reading.

## Findings

- tests/live.rs `missing_indexes_run_with_their_columns` — body sits in `if let Some(row) = rows.first()`; on a server with no recorded misses (the usual fresh 14330) nothing is asserted, not even the column list (a result with 0 rows has no column names via `column_names`). Test passes while the script is broken or the columns are wrong. Fix: seed a miss (table + repeated filtered query on an unindexed column) and retry like Locks, or assert columns from `Event::Rows` metadata even when empty.
- tests/live.rs same test — `create_index` only asserted `starts_with("CREATE INDEX")`. Criterion: equality columns, then inequality, then INCLUDE. A swapped order, a missing `, ` separator, or a dropped INCLUDE passes. Needs a seeded miss with equality + inequality + include, asserting the full string tail.
- tests/live.rs same test — `improvement` formula (`avg_total_user_cost * avg_user_impact * (user_seeks + user_scans)`) and DESC ordering, and `engine_started` non-null, are never asserted. Wrong measure (e.g. seeks only) goes undetected.
- tests/live.rs `waits_leave_out_the_benign_waits` — asserts only `SLEEP_TASK`/`WAITFOR` absent; the fixed exclusion list is otherwise untested. Also vacuous if those waits never accumulated (nothing proves they were present without the filter), so a removed exclusion passes on a quiet server. Cheap strengthening: run `WAITFOR DELAY '00:00:01'` first so WAITFOR is certainly in the DMV. No assertion on rows being non-empty or ordered by `wait_ms` DESC.
- `delta-key: wait_type` on waits.sql — no test of the bundled script's parsed `delta_key` (`src/diag/mod.rs` test only covers a synthetic header). Dropping the header line from waits.sql breaks the compare feature and no test fails. Add a unit test: bundled "waits" parses with `delta_key == Some("wait_type")`.
- tests/live.rs `locks_list_the_waiting_request_first...` — `locks` count column and the GROUP BY are not exercised (holder has a single row lock + IX/object locks; no grouping assertion, e.g. a multi-row update giving `locks > 1` for one key/mode). `is_me` not asserted (neither 1 nor 0). Removing GROUP BY collapse or breaking `@@SPID` comparison passes.
- tests/live.rs `open_transactions_list_a_sleeping_holder...` — `is_me = 1` for the caller's own transaction untested (only `0`); `started`, `age_s`, `last_statement` never asserted (criterion names all three). Second result set (`log_reuse_wait_desc`) checked only for column names, not that it has a row per database / non-empty values.
- tests/live.rs `index_usage_flags_a_written_never_read_index_but_not_the_primary_key` — exemption for unique indexes/constraints (`is_unique`, `is_unique_constraint`) untested; only PK is. Removing those two predicates passes. Also: never-touched index with no usage-stats row (LEFT JOIN, `updates = 0` → `unused = 0`) and heap (`'HEAP'` name) untested; the "left join" criterion edge case is not covered since the target index has a stats row from the INSERT.
- tests/live.rs `column_names` helper — indexes `rows[0]`; panics with an index error instead of a message when the script returns no rows (affects locks/open-tx/waits/index-usage failure diagnostics). Minor.
- src/diag/mod.rs unit tests — gate test (`every_bundled_script_passes_the_read_only_gate`) iterates `BUNDLED`, so the 5 new scripts are covered automatically. Good; no finding. `load(...).len() == 7` and `BUNDLED_TITLES` cover listing and ordering.

## Summary
Gate/listing criterion covered. Per-script criteria covered only at column-name level plus one behaviour each; missing-indexes (criterion-critical `create_index` composition, vacuous when empty) and waits delta-key are real gaps.




