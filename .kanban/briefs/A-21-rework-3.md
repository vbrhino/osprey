# A-21 — Cancel works everywhere

You implement card A-21 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/A-21-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Finding of the fresh-eyes review (2026-11-11), verified by the reviewer unless marked code-read:

Verified: cancel pressed at 8 s on a half-open connection, failure only at 30 s; cancel is not honoured during BEGIN TRANSACTION, rollback or catalog requests (`src/db/worker.rs:621,245`).

## Constraints
- Test servers: SQL Server 127.0.0.1:14330 (sa), Redis 127.0.0.1:16379, Elasticsearch 127.0.0.1:19200 (elastic),
password `Local_Test_9!`. Never use port 1433 (a tunnel to a client's server), 6379 or 9200. To simulate a
dropped or half-open connection, put a small local TCP proxy (a thread with two sockets) in front of 14330 or
16379 inside the test and kill it. Reference probes of the reviewer (read them, do not copy blindly):
`/private/tmp/claude-501/-Users-rhino-Work/4065dc88-11c0-4c3b-ac46-d61924799dde/scratchpad/probe/src/`.
- Live and UAT: prefix `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!'` to `cargo test --test <live|live_redis|live_es|uat> -- --ignored --test-threads=1`.

## Working rules
- Commit after every step that compiles (`git add -A && git commit -m "<id>: <step>"`).
- Edit files with your edit/write tool, never with a long heredoc in bash.
- Build in this worktree's own `target/`; never set `CARGO_TARGET_DIR` to a shared dir.
- `src/ui/app.rs` holds the struct, constructors and `impl eframe::App`; methods go to `src/ui/app/*.rs` by
  concern, tests to `src/ui/app/tests/*.rs`.

## Boundaries
`src/db/worker.rs`, `src/ui/app/**`, `tests/live.rs`.

## Acceptance criteria
- [ ] live with a half-open proxy: Cancel returns within 1 s
- [ ] a tree request can be cancelled (test)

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
# A-21 review — test-coverage r2

Delta judged: 53c6812. `cargo test -q --lib` not rerun for live tests (ignored, need MSSQL_TEST_*).

## r1 findings

1. Fixed — `a_tree_request_on_an_open_reader_can_be_cancelled_without_losing_the_connection` explores healthy first (reader open), then stalls and cancels.
2. Fixed — same test asserts message is exactly `"cancelled"` (dropping the `checked` early return would append `; cancelled`) and `assert_silent` (no Disconnected/lost event).
3. Fixed — `a_stale_cancel_flag_does_not_cancel_the_next_tree_request`; fails if the reset in `handle` is removed.
5. Fixed — `every_command_that_waits_on_the_server_can_be_cancelled` covers Definition, TableDetails, ScriptSubject, Search, ReadSchema, LoadCatalog, UseDatabase, Health, each on a fresh stalled worker, message `"cancelled"` and < 1 s.
6. Not required (low priority in r1).
7. Fixed — `a_wait_ends_on_the_flag_and_otherwise_returns_the_answer` covers `cancellable` and `wait_for` with flag unset and set.

## Not fixed

4. src/db/worker.rs (`checked` Cancelled arm; `execute` cancel arms for the plan-request drain, plan-off drain, and ROLLBACK drain) — still no test. Only the BEGIN arm (read-only test) and the batch arm are covered. A wrong flag in any of these arms (e.g. `cancelled` left false after a plan-off cancel, so the query reports success or a lost connection) passes the suite. No new defect introduced by the fix.



