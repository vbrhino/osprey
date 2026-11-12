# F-03 — Diagnostics: top queries, database properties, Query Store, jobs, deadlocks

You implement card F-03 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/F-03-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Bundled scripts, second batch.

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
- [ ] top queries (`sys.dm_exec_query_stats` grouped by `query_hash`, statement text, averages, `creation_time`) by CPU and by logical reads
- [ ] database properties: compatibility, recovery model, collation, RCSI, Query Store state, files with growth, last full/diff/log backup with age (msdb; `n/a` when unreadable)
- [ ] Query Store top consumers and regressed queries (last hour vs previous 7 days) from `sys.query_store_*`; with Query Store off the result says so (one row) instead of failing
- [ ] agent jobs: name, enabled, last outcome, duration, next run, running now (msdb `sysjobs`, `sysjobhistory`, `sysjobactivity`, `sysjobschedules`); deadlocks: `sys.fn_xe_file_target_read_file('system_health*.xel', …)` filtered on `xml_deadlock_report`, last 24 h, time and victim columns plus the XML
- [ ] each passes the gate test and runs on 14330 (Agent/Query Store may be empty there: assert columns, not rows)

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


## Rework round 3: fix these review findings (your code is on this branch)

### test-coverage
# F-03 review — test-coverage (r2)

Re-review of r1 findings against 841bc9b. No live run (no MSSQL_TEST_* env).

## r1 findings
- n/a backups — fixed: `a_database_without_backups_shows_n_a_in_the_backup_columns` (tempdb, all six columns). Unreadable-msdb case still untested/unimplemented (script errors instead of `n/a`); needs a script decision, not a test fix — noted, not blocking.
- missing columns — fixed: expected lists now cover the card's columns.
- one-loop-hides-rest — fixed: failures collected, one assert.
- Query Store on — fixed: `query_store_scripts_list_what_ran_when_query_store_is_on` (scratch DB, flush, `ok` row with marker; regressed never says off). Regression threshold / 1h-vs-7d split still unasserted (needs seeded history; accepted limitation).
- top-queries order/unique hash — fixed: `top_queries_rank_by_their_own_measure_with_one_row_per_query_hash`.
- delta-key — fixed: `the_bundled_top_queries_scripts_diff_by_query_hash`.
- deadlocks filter — fixed (`<deadlock` per row). The 24 h window is still unasserted (cheap: all `time` >= now-24h); minor.

## New defects from the fix
- diagnostics/mssql/top-queries-{cpu,reads}.sql (rewritten to ROW_NUMBER/window form so statement text matches the offsets) — no test asserts the statement text. The pre-fix `MAX(sql_handle)` + offsets bug (wrong/garbled statement) would pass every current test, which only check column names, order and hash uniqueness. Add: run a uniquely-marked statement (e.g. `SELECT 'tq_marker' ...` repeated, as in the ranking test), find its row by `query_hash`/`statement`, assert `statement` contains the marker and no garbage prefix.
- tests/live.rs `top_queries_rank_...`: `query_hash` NULL rows (possible in dm_exec_query_stats) are filtered out of `hashes`, so `hashes.len() == rows.len()` fails spuriously when one NULL-hash group exists. Count NULLs separately or tolerate at most one.



