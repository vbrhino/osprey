# F-25 — Redis memory analysis

You implement card F-25 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/F-25-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Read-only commands only (all on the allow list).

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
`src/kv/` (worker command + pure aggregation), `src/ui/app/**`, `tests/live_redis.rs`.

## Acceptance criteria
- [ ] states sample size and that totals are extrapolated
- [ ] cancel stops scanning; never `KEYS *`
- [ ] the largest key of a test set ranks first (live test)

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
# F-25 review — test-coverage (r1)

Static review of `git diff build...HEAD`. Tests not run (live tests need Redis).

## Findings

1. tests/live_redis.rs:1226 `a_cancelled_analysis_reports_cancelled` — flaky and weak.
   - `handle()` runs `cancel.store(false)` at the start of `Analyse`. The spinner thread must set the flag again before the first `cancelled()` check. If it loses that race, the analysis finishes and the test fails for the wrong reason.
   - It only proves a cancel seen at the first SCAN check. It does not cover the check between pipelines, which a bug could drop. It also does not show that scanning stops: no assertion that fewer keys were read, or that no `TYPE`/`MEMORY` went out after the cancel.
   - Why it matters: criterion "cancel stops scanning" is only half guarded.
   - Fix: raise the flag only after the first partial progress, or drive `analyse` in a unit test with an injected cancel flag, and test a cancel that lands after the SCAN loop.

2. src/kv/worker.rs:621 — "never `KEYS *`" has no test.
   - A regression to `KEYS *` passes every test, since the result shape is identical.
   - Fix: a live test that reads `INFO commandstats` before and after and asserts `cmdstat_keys` is absent or unchanged while `cmdstat_scan` grew. Or extract the SCAN loop into a testable function.

3. tests/live_redis.rs:1189 — the live "largest key ranks first" test does not check that the sample size is stated or that totals are extrapolated.
   - `note.contains("totals are")` matches both the exact and the extrapolated note. `sample.contains(" keys")` matches almost any string.
   - Nothing live uses `sample < DBSIZE`. Truncation to `sample`, SCAN dedupe and the `DBSIZE` pairing are untested.
   - Fix: seed more than N keys, call `analyse(&worker, N)`, and assert `cell(1,1) == "N of <dbsize> keys"` and that the note contains "extrapolated".

4. src/kv/worker.rs:675 `usage_of` — untested pure helper that holds the TTL mapping.
   - Not covered: TTL `-1` → `None` (feeds "keys without TTL"), `-2` and `type=none` → dropped, and a `MEMORY USAGE` nil → dropped.
   - A bug here, such as treating `-1` as `Some`, would empty the no-TTL table, and no test would fail.
   - Fix: unit tests for `usage_of`, one per reply shape. Also assert in the live test that a seeded key with `EXPIRE` has a TTL and one without has "none".

5. src/kv/memory.rs (tests) — gaps in aggregation:
   - `by_type` has no test. It has no assertion on per-type bytes or on the extrapolated columns.
   - The `TOP` = 20 cap is not tested for `top_keys` or `namespaces`. Use 25 keys and expect 20 rows.
   - An empty sample (an empty DB, `sampled == 0`) is not tested. This is the `Scale::up` divide-by-zero guard, and `report(&[], 0)` should not panic and should say "exact".
   - The summary rows for sampled memory and for keys without TTL are not asserted.
   - The namespace extrapolated columns (`keys (extrapolated)`, `bytes (extrapolated)`) are not asserted.

6. src/ui/app/tests/redis.rs:584 — only the happy path is covered.
   - Nothing checks that `analyse()` sends nothing on a non-Redis tab, a busy tab or a blocked tab. Those guards in `run.rs` could be deleted without a failing test.
   - `failure_of(Analyse)` and `reopens(Analyse)` (revival after a lost connection) are untested. `Execute` and `Scan` have such tests, so this is a coverage hole next to existing ones.

7. tests/live_redis.rs:1214 — cleanup runs after the asserts.
   - A failed assert leaves `mssql-ui-test:analyse:*` and the 200 KB key in the DB. A later run then ranks that stale key first and gives a false pass or fail.
   - Fix: run the cleanup before the asserts, or use a guard that cleans on drop.




