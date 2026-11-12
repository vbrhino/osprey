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


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
# A-21 review — test-coverage r1

Ran `cargo test -q --lib`: 1425 pass. The three live tests are `#[ignore]` (need MSSQL_TEST_*); not run here.

## Findings

1. tests/live.rs:4313 (`a_tree_request_can_be_cancelled`) — asserts only the `ExploreFailed "cancelled"` event and the time. The stall is set before the first explore, so the cancel hits the *first-use reader connect* (`reader()`), not a wait on an open reader. A bug where `read()`/`cancellable` covers only the connect, but the catalog query waits (`catalog::children` over an already-open reader) ignore the flag, would pass. Add a variant: explore once healthy (reader open), stall, explore again, cancel.
2. tests/live.rs:4313 — no assertion that the main connection survives a cancelled tree request (the new `checked` early return on `CANCELLED`, "says nothing of the main connection"). Missing: after the cancel, a follow-up query/explore on the stalled-then-unstalled path, or at least that no `Disconnected`/lost event follows. Mutating `checked` to drop the early return (marking the connection lost on a cancelled read) is uncaught on a healthy connection; on the stalled proxy it is masked.
3. src/db/worker.rs:424 — `uplink.cancel.store(false)` at the top of `handle` (stale flag must not cancel the next command) has no test. Removing it breaks nothing in the suite; a flag left set by a finished command would cancel the next tree request/query immediately. Needs a live test: cancel after the command ended (or before), then run a command and expect success.
4. src/db/worker.rs:313-321 — the new `checked` branch `Err(QueryError::Cancelled) => slot.lose(...)` with `"…; cancelled"` (cancel during the ALIVE_QUERY probe) is untested. Same for `execute` branches: cancel during the plan-request `drain`, the plan-off `drain` and the `ROLLBACK_TRANSACTION` drain (each sets `cancelled = true`). Only the BEGIN path is covered (read-only test). A wrong flag (e.g. plan-off cancel leaving `cancelled` false) is uncaught.
5. Coverage of "every await on the SQL client goes through the cancellable wait": only `Explore` is exercised. `Definition`, `TableDetails`, `ScriptSubject`, `Search`, `Schema`, `Catalog`, `Health`, `UseDatabase` (`use_database`/`report_context`/`context`) and `revive`/`reopen(cancel)` each got a changed call but no test. A table-driven live test over these commands behind the half-open proxy would catch a missed `read()` wrapper or an un-passed `cancel`.
6. tests/live.rs:4271 vs 4290 — `a_cancel_on_a_half_open_connection…` and `a_cancel_reaches_the_backstop…` are identical except `read_only`; the first stalls at the first batch drain, the second at BEGIN. Both are fine as distinct paths, but the first is not asserting what its comment claims (reopen not blocking the report): it only checks the event order/time and does not check that the worker is usable or that `Disconnected` follows without hanging past the connect timeout. Weak but acceptable; low priority.
7. src/db/worker.rs unit test `a_set_cancel_flag_ends_a_wait_on_work_that_never_finishes` — covers `cancellable` only. `wait_for` (the path every `drain` uses, including its `Ok(Ok(_)) if cancel` branch that discards a finished answer) has no unit test, and neither has the "unset flag lets finished work through" case for `cancellable` (a mutation that always returns `None` passes). Both are cheap pure-tokio unit tests.

## Verdict

Acceptance criteria are each named by a live test (1 s cancel; tree cancel), so no criterion is wholly missing, but the tree test misses the main bug class (finding 1) and the stale-flag reset (3) is unguarded.



