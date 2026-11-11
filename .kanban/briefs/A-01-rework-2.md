# A-01 — Redis over TLS works; a dead worker thread is reported

You implement card A-01 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/A-01-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Finding of the fresh-eyes review (2026-11-11), verified by the reviewer unless marked code-read:

rustls 0.23 has both `aws-lc-rs` (tiberius/tokio-rustls) and `ring` (ureq) enabled; redis-rs asks for the process default provider and panics: `Could not automatically determine the process-level CryptoProvider`. The UI treats the closed channel as no events (`src/kv/worker.rs:184`, `src/ui/app.rs:404`).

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
`src/main.rs`, `src/ui/app.rs`, `src/ui/app/**`, `src/kv/worker.rs`, `tests/live_redis.rs`. No Cargo.toml change unless a feature flag of an existing dependency is the cleanest fix (say so in the report).

## Acceptance criteria
- [ ] a `rediss://` connect (TLS profile against a TLS-less server is fine: it must end in `ConnectFailed`) never panics the thread (test)
- [ ] a link whose worker thread ended shows `connection thread stopped` and its running tab fails (test with a dropped fake handle)
- [ ] SQL TLS and ES https keep working (live suites green)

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
# A-01 review — test-coverage (r1)

Ran `cargo test -q`: green.

## Findings

- src/ui/app/tests/tabs.rs:487 — Only the SQL backend (`app_on_test_channels`) is exercised for the new `Disconnected` arm in `drain_events`. The card's driving case is a dead *Redis* thread, and `Backend::events()` has Kv/Es arms. A bug where the Kv/Es receiver is not drained, or is drained differently, passes. Add a Redis (redis.rs) and/or ES test with a dropped handle. Medium.
- src/ui/app/tests/tabs.rs:487 — AC2 says "a link whose worker thread ended shows `connection thread stopped`". The test only covers a link with a running query (tab Running). The headline case, a link stuck connecting/idle with no running tab, is not asserted: after drain, `link.session.status` is never checked, and no test shows the link-level message when `query_id` is None. If `fail_link` only surfaced via the tab, this would go unnoticed. Add: connect, drop the handle before any query, drain, assert session status Failed("the connection thread stopped"). Medium.
- src/ui/app/tests/tabs.rs:503-504 — `drain_events()` is called twice with no stated purpose. The second call re-fires `thread_stopped` every frame for a still-present dead link; the test never asserts what repeated frames do (e.g. does not clobber a later status, no per-frame churn). Either assert idempotence deliberately (state unchanged, a newer status not overwritten) or drop the second call. Low.
- src/main.rs:47 — The TLS test asserts `!message.contains("CryptoProvider")` on a `ConnectFailed`. The real regression catcher is the `recv_timeout` match (a panicked thread yields `Err`), so the message assertion is near-trivia. Also `install_crypto_provider()` is called in the test, so it proves the provider works once installed but not that `main` calls it (removing the call from `main` keeps it green). Acceptable for the AC as worded; consider noting that gap. Low.
- Draining order (events held before the disconnect are applied first): covered by the `Rows` assertion (`sets.len() == 1`). No finding.
- AC3 (SQL TLS / ES https live suites): not coverable by unit tests here; not run in this review. Confirm the live suites ran green outside this review.




