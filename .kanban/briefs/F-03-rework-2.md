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


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
# F-03 review — test-coverage (r1)

Ran nothing live (no MSSQL_TEST_* env); judged from diff + SQL.

- tests/live.rs:3640-3708 — `n/a` for unreadable/missing backups (AC 2) has no assertion. A never-backed-up DB (e.g. `tempdb`) must show `last_full_backup = 'n/a'`; replacing a COALESCE default with NULL or '' passes today. Add that row check. Note also: if msdb is truly unreadable the whole query errors (LEFT JOIN on msdb.dbo.backupset), no `n/a` — AC untested and arguably unimplemented.
- tests/live.rs:3640-3708 — column list for "Database properties" omits `diff_age_hours`, `log_age_hours`, `snapshot_isolation`, `state`, `files`; "Top queries by reads" omits `executions`/`avg_cpu_ms`; "Query Store top consumers" omits `executions`/`forced`; Agent jobs omits `last_run`; Deadlocks omits `victim_statement`. Dropping a column the card lists (age for diff/log, "duration") would not fail.
- tests/live.rs:3695-3706 — all seven scripts in one loop/test: first failure hides the rest; a typo in one script gives no signal on the other six. Prefer per-script assertion collection (collect failures, assert once) or separate tests.
- tests/live.rs — nothing asserts Query Store *on* behaviour: status `ok` rows, the regressed ratio/1.5× threshold and the 1h vs previous-7d split. A swapped window or inverted comparison passes. Needs a DB with Query Store enabled and seeded stats (or at least: with QS on, no 'Query Store is off' row appears).
- tests/live.rs:3720-3740 — Query Store-off test relies on `master` having QS off; asserts via a pre-check so fails loudly, OK, but it only covers the off path of `actual_state > 0` (a read-only QS state, actual_state=1 vs 2, is untested).
- diagnostics/mssql/deadlocks.sql — `xml_deadlock_report` filter and the 24 h window are untested (no assertion that rows, if any, have `time` within 24 h and a `deadlock_xml` containing `<deadlock`). Cheap to add: assert all returned `time` values >= now-24h and xml parses.
- diagnostics/mssql/top-queries-*.sql — "grouped by query_hash" is untested: no check that `query_hash` is unique across rows, nor that the CPU script is ordered by CPU and the reads script by reads (swapped ORDER BY passes; the two scripts are near-identical copies). Assert `total_cpu_ms` desc in CPU, `total_reads` desc in reads.
- src/diag/mod.rs:276-282 — new `delta-key: query_hash` headers on both top-queries scripts have no unit test (existing test only covers waits). Dropping the header silently breaks Compare.
- src/diag/mod.rs:310 — `len() == 14` just restates the table; low value but harmless (not a finding on its own).

Gate test and listing test do cover all new scripts via BUNDLED / title list: OK.



