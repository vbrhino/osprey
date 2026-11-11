# A-02 — SQL: no hidden 30 s timeout; a poisoned client is dropped

You implement card A-02 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/A-02-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Finding of the fresh-eyes review (2026-11-11), verified by the reviewer unless marked code-read:

tiberius 0.13 defaults `command_timeout` to 30 s and `to_tiberius` never sets it (`src/conn/config.rs:56-73`). After the timeout the out-of-sync client goes back in its slot; rollback fails; every later run fails with "connection was left out of sync".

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
`src/conn/config.rs`, `src/db/worker.rs`, `tests/live.rs`.

## Acceptance criteria
- [ ] live: `SELECT 1 WAITFOR DELAY '00:00:40' SELECT 2` (writable profile) returns both rows
- [ ] live: after a forced protocol error the next run reconnects or says the connection was lost; never `left out of sync` forever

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
# A-02 review — test-coverage (round 1)

Ran `cargo test -q`: pass (live tests ignored, not run here).

Findings:

- src/db/worker.rs `loses_connection` (new) — no test at all, not even a pure one. The Io/Protocol/Tls vs Server split is the core of the fix; a bug that adds `Error::Server` (drops the connection on every failed statement) or removes `Io` passes everything that runs without a server. The only coverage is one live test that hits `Protocol`. Add a unit test over constructed `Error::Io`, `Error::Protocol`, `Error::Server`/other (negative case) — cheap, no server needed.
- tests/live.rs `a_protocol_error_drops_the_connection_and_reports_disconnected` — only the `Protocol` branch and only the main-batch stream error (`QueryError::Driver` arm) are exercised. Untested: the `Io` branch (e.g. proxy closes the socket mid-query), and the `lost = loses_connection(..)` assignments after BEGIN TRANSACTION, plan-request on, plan-request off, and ROLLBACK. The `!lost` guards on the plan-off and rollback drains are unpinned: removing them would send more commands on a dead client and still pass. Needs at least a read-only (guarded) profile variant of the proxy test, and an Io variant.
- tests/live.rs same test — does not assert `QueryFailed` precedes exactly one `Disconnected` with nothing between (second `recv_timeout` takes the next event, but a duplicate `Disconnected` or a later stray event is never checked). Minor; add a silence check (`SILENCE`) after.
- tests/live.rs same test — corruption is timed by `sleep(STARTED)` against a 5 s `WAITFOR`; if the query had not started on the server by then the corrupt header lands elsewhere (still a protocol error, so it still passes). Acceptable, but the test cannot tell which phase failed.
- src/conn/config.rs `to_tiberius_sets_no_command_timeout` — fine for the config; but nothing proves the worker's connect path (worker.rs:516) uses it other than the live 40 s test. Adequate given the live test; no action.
- Criterion 2 "next run reconnects or says lost": covered by the "not connected" assertion. No finding.



