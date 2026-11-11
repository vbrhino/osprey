# A-03 — Detect dead connections and reconnect once

You implement card A-03 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/A-03-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Finding of the fresh-eyes review (2026-11-11), verified by the reviewer unless marked code-read:

A dropped connection is never detected: SQL keeps failing with "connection was left in an inconsistent state", Redis with "Broken pipe", while the UI shows connected (`src/db/worker.rs:341-345`, `src/kv/worker.rs:267-272`, `src/ui/session.rs:91`).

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
`src/db/worker.rs`, `src/kv/worker.rs`, `src/ui/app/**`, `tests/live.rs`, `tests/live_redis.rs`.

## Acceptance criteria
- [ ] live with a killable local proxy: after the proxy dies and comes back, the next SQL run succeeds and the status said `reconnecting`
- [ ] same for Redis
- [ ] a reconnect that fails emits `Disconnected` with the reason; the tree reloads after a reconnect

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
# A-03 review — test-coverage — round 1

Scope: `git diff build...HEAD`. `cargo test -q` green (lib 1048 passed); live suites not rerun here.

Covered: AC1 (`tests/live.rs` reopen in tempdb), AC2 (`tests/live_redis.rs` reopen in db 3), AC3 failed reopen for SQL (`break_and_expect_lost`) and Redis, and the SQL tree reload (`src/ui/app/tests/tree.rs:7`). The explorer → `checked` → `Lost` path is covered too.

## Findings

- `src/db/worker.rs:513`, `src/kv/worker.rs:344`: no test for `Health` on a lost or dying connection.
  - Neither `Health` on `Slot::Lost` (answers `the connection was lost`, does not reopen) nor a health poll that finds the socket dead and marks it `Lost` has a test.
  - That is the main VPN-drop case: the user is idle and the poll finds the loss first.
  - Two plausible bugs go uncaught:
    - adding `Health` to `reopens` makes polls reconnect, or `Disconnect` the link while the network is down;
    - a poll that does not mark the slot `Lost` leaves a dead client that fails every later run.
  - Add one live test per worker: kill the proxy, poll `Health` (expect a lost failure and no `Connected`), poll again (expect `the connection was lost`, still no `Connected`), revive, run, expect `Connected` … `QueryDone`.
- `src/kv/worker.rs:316`: no test for a Redis `Scan` that hits a dead socket (`Failure::of` → `slot.lose()`), or for a `Scan` that reopens.
  - The SQL explorer has this test; the Redis key tree does not.
  - If `failure.lost` were ignored in the `Scan` arm, the dead socket would stay in the slot, and no test fails.
- `src/db/worker.rs:523`, `src/kv/worker.rs:361`: no test that `Disconnect` on a `Lost` slot closes it for good.
  - Plausible bug: a change that keeps `Lost` across `Disconnect`, or an early `revive` in that arm, silently reconnects a link the user closed.
  - Test: kill, run (lost), `Disconnect`, revive, run → `not connected` with no `Connected`.
- `src/db/worker.rs:444`: no test for the `UseDatabase` loss path. A `USE` on a dead socket should mark the slot `Lost` and fail with `…reconnecting on the next run`.
  - It has its own `loses_connection` branch, separate from `query`.
  - If that branch fell back to `Slot::Open`, the dead client would stay, and no test catches it.
- `src/ui/app/tests/tree.rs:7`: AC3's "tree reloads after a reconnect" is tested for SQL only.
  - No test checks that a `Connected` on a Redis link resets the key tree (`link.keys.reset()`), during a run or otherwise.
  - Dropping that reset would leave the Redis key tree showing the keys of the dropped session.
- `tests/live.rs:2210`, `tests/live.rs:2243`, `tests/live_redis.rs:938`: these assertions use `contains("reconnecting")`, which `reconnecting failed: …` also satisfies.
  - The loss message is fixed (`the connection was lost, reconnecting on the next run`), so assert `ends_with` that, as `break_and_expect_lost` does.
  - Otherwise a worker that tries to reopen inside the failing run, which the card forbids ("never replayed"), would still pass the first assertion.
- `src/kv/worker.rs:231` (minor): the fallback has no test. When the reopened server refuses `SELECT <n>`, the worker lands in the profile's db and the UI is told that db. This is low risk; a unit or live test with an out-of-range index would cover it.




