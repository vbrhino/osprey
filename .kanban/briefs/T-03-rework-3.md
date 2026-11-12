# T-03 — UAT report page

You implement card T-03 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/T-03-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
The report the owner reads after a UAT run.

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
`tests/uat/support.rs`, `examples/uat_report.rs`.

## Acceptance criteria
- [ ] after a UAT run plus `cargo run --example uat_report` the page lists every scenario with its steps and screenshots in order
- [ ] a failed scenario is marked failed and shows its last screenshot
- [ ] dark page, relative image paths, opens from `file://` with no network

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
# T-03 review — test-coverage (round 2)

Run: `cargo test --example uat_report` 4 pass; `cargo test --test uat` 1 pass (new `relative` test), 11 ignored.

Fixed from round 1:
- passed scenario, several scenarios plus summary count, no-result scenario, zero-step failed scenario: `every_scenario_is_listed_with_its_own_result`, `a_failed_scenario_ends_on_its_last_shot` (exactly one `shot last`).
- dark ground and offline: `the_page_is_dark_offline_and_escaped`.
- bundled test split into four named tests.
- `relative` (relative image paths): `a_screenshot_is_logged_relative_to_the_uat_directory`.
- stale-scenario truncation: `LOG_STARTED` empties the log once per run; the code is correct, but see below.

Still open:
- tests/uat/support.rs:~468 — `Drop for Uat` has no test. The pass/fail write via `!std::thread::panicking()` is the writer half of AC2 ("a failed scenario is marked failed"). Inverting it, or dropping the `passed` line, leaves every test green, because the parser tests use hand-written logs. Also no round-trip test proves the writer's keys (`scenario`, `start`, `step`, `file`, `passed`) match what `parse` reads. The ignored UAT scenarios are the only place a `Uat` is built; a test that builds one inside `catch_unwind` (panicking vs. not) and reads the log would cover both gaps.
- tests/uat/support.rs:~131 — the `LOG_STARTED` truncation has no test; removing it passes all tests. Lower severity, covered only manually.




