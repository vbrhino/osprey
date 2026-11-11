# S-06 — Server health: SQL Server

You implement card S-06 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/S-06-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
SQL Server health figures through standard DMVs.

## Constraints
- Test servers: SQL Server 127.0.0.1:14330 (sa), Redis 127.0.0.1:16379, Elasticsearch 127.0.0.1:19200 (elastic),
password `Local_Test_9!`. Never use port 1433 (a tunnel to a client's server), 6379 or 9200.
- Queries as the architecture names them; `sys.dm_db_log_space_usage` is per current database. msdb may be
  unreadable: the backup item is then `n/a`.
- Live: `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' cargo test --test live -- --ignored --test-threads=1`.

## Working rules
- Commit after every step that compiles (`git add -A && git commit -m "<id>: <step>"`).
- Edit files with your edit/write tool, never with a long heredoc in bash.
- Build in this worktree's own `target/` (the default); never set `CARGO_TARGET_DIR` to a shared dir.

## Boundaries
`src/db/health.rs`, `src/db/mod.rs`, `src/db/protocol.rs`, `src/db/worker.rs`, `tests/live.rs`.

## Acceptance criteria
- [ ] `Command::Health` runs the fixed queries of the architecture one by one on the open connection, outside the read-only gate, and sends `Event::Health`; a query refused for permissions becomes an item `n/a (needs VIEW SERVER STATE)` (or the permission the error names) and the others still report
- [ ] pure `assess(raw: &SqlHealthRaw) -> Health` applies the levels of the architecture (table tests: 15 % free → warn, 8 % → bad, log 96 % → bad, FULL with last log backup 30 h ago → warn, 2 blocked → warn); headline = the most severe item, else `disk <n> % free`
- [ ] live test on 14330: Health on `master` and on a user database returns items for uptime, disk, log, recovery model and blocked requests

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
# S-06 review r1 — test-coverage

Findings:

1. src/db/health.rs:~446 (`the_headline_is_the_most_severe_item_else_the_disk`) — the Bad item (Log) comes before the Warn item (Blocked) in display order, so a "first item at warn or worse" headline also passes. The test's own comment claims it guards that bug; it does not. Put the Warn item first (e.g. blocked=2 plus a Bad disk, since Disk precedes Log, or a Bad blocked is impossible, so use warn-Disk + bad-Log) and assert the Bad one wins.
2. src/db/health.rs `needs()` — pure helper that maps server refusals to `n/a (needs …)` has no unit test. The criterion's "or the permission the error names" is only covered live for VIEW SERVER STATE. Untested: "The SELECT permission was denied…" -> `needs SELECT`, message without " permission" -> `needs access to the database`. A change to the split or the "The " trim would go unnoticed offline.
3. src/db/worker.rs:324-331 — no test for `Command::Health` while not connected (`HealthFailed("not connected")`), nor for a non-permission query error becoming `HealthFailed`. Both are explicit branches of the criterion. Also no test that Health works on a read-only connection ("outside the read-only gate"); a regression routing it through the gate passes every current test.
4. src/db/health.rs `assess` — untested branches that carry the "others still report" guarantee: `volumes` Err (item "Disk" n/a, headline `disk n/a`), empty volume list, `backups` Err, `backups` Ok with `recovery` Err (model None => log backup silently Ok), `full_hours_ago` None ("never"). Only the uptime Err path is tested.
5. src/db/health.rs `the_headline...` — multi-volume case untested: headline must be the least free volume (`reduce(f64::min)`), and volumes sorted by mount. A single-volume fixture cannot catch picking the first/last/most-free volume. Add two volumes.
6. src/db/health.rs log test — boundary 95 untested (only 96): `>` vs `>=` on LOG_BAD_USED goes unnoticed, while the other three thresholds are tested at their edge. Add (95.0, Warn).
7. src/db/health.rs `uptime()`, `ago()`, `free_percent` (total 0 => 100) — pure helpers with branches (d/h/m formats, 48 h switch to days) and no test; display strings reach the user's pill/panel.
8. tests/live.rs `a_figure_the_login_may_not_read…` — asserts only Uptime n/a and Recovery model ok; does not assert that other readable items (Log, Blocked, Disk) report, nor that the permission-denied path for a non-server-state error (e.g. msdb backupset, DENIED 229) names the permission. Weak for a limited login: the criterion is "the others still report".

Criteria coverage: 15 %/8 %/log 96 %/FULL 30 h/2 blocked table tests exist; live master + user DB test exists. Findings 1 and 3 are real defects in test strength; the rest is gaps.




