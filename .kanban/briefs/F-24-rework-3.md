# F-24 — Kill session from Activity

You implement card F-24 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/F-24-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
A write, deliberately behind the gate (section `DBA tools, diagnostics, editor and grid helpers` of `.kanban/architecture.md`).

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
`src/ui/app/**`, `src/ui/run_gate.rs` if needed.

## Acceptance criteria
- [ ] refused on a read-only profile without the single-use override (tested)
- [ ] never offered for the app's own session
- [ ] a permission error is shown verbatim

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
# F-24 review — test-coverage (r2)

`cargo test -q`: 1361 passed.

## r1 status
1. Own session "never offered" — NOT fixed. `kill_link` (`src/ui/app/kill.rs:33`) is still row-independent, so the menu offers `Kill session…` on the own row. `the_apps_own_session_is_never_killed` (`tests/kill.rs`) still only checks the refusal after a direct `kill_session` call. Nothing fails if the entry is offered on the own row, which is what the AC forbids.
2. Menu click path — fixed. `clicking_kill_in_the_session_menu_asks_about_that_session_in_a_query_tab` right-clicks the `session` cell, clicks the entry and reaches the question; `is_kill_entry` dispatch by label identity.
3. `kill_link` helper — not fixed, no direct test (set without `is_me`/`session` gets no entry). Low priority; the menu test covers the positive case only.
4. Dialog content — fixed: the menu test asserts session, login, host, open transactions, statement. `target_of` edge cases (non-numeric id, truncation, missing statement) still untested; low priority.
5. blocked / refused_while_running — unchanged, low priority.
6. Own tab — fixed: asserts the active tab title is `KILL 53` after Confirm.

## Remaining blocker
- `src/ui/app/kill.rs:33` + `src/ui/app/tests/kill.rs` (own-session test) — AC 2 says "never offered"; offer is unconditional per row and untested. Make the menu row-aware (or otherwise drop the entry on `is_me = 1`) and add a test that right-clicking the own `session` cell lists no `Kill session…`; or have the card owner explicitly accept refusal-on-click as the reading of the AC.



