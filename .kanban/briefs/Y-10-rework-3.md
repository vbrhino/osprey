# Y-10 — Readable connect-timeout message (Redis TLS hint)

You implement card Y-10 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/Y-10-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Owner bug (WSL): Test connection on a new Redis profile shows `Resource temporarily unavailable (os error
11)`. That is EAGAIN: the socket read timeout fired, the TCP connect worked but the server never answered
(`connect` in `src/kv/worker.rs`: `get_connection_with_timeout`, then `INFO server`). Typical cause: TLS
mismatch (server wants TLS, e.g. Azure Cache for Redis on 6380, and gets plain RESP; or the reverse).

## Constraints
- In `error_text` (or where kv errors become UI text): an I/O timeout (`ErrorKind::WouldBlock` or
  `TimedOut`, `RedisError::is_timeout()`) becomes `No answer from <host>:<port> within <n> s. Check TLS:
  this profile connects with TLS on|off; Azure Cache for Redis needs TLS on port 6380.` Use the real
  timeout value and the profile's TLS flag. Other errors keep their text.
- A TLS handshake failure against a plain server keeps a clear message (existing test in `src/main.rs`).
- Same text for Test connection and for opening the connection (one mapping).
- Check the SQL and ES connect paths for the same raw `os error 11`/`35` and map timeouts there the same
  way (without the Redis TLS hint; ES: `No answer from <url> within <n> s`).

## Boundaries
Error text mapping in `src/kv/worker.rs` (and the SQL/ES equivalents if they leak raw timeouts), tests.

## Working rules
- Commit after every step that compiles (`git add -A && git commit -m "<id>: <step>"`).
- Edit files with your edit/write tool, never with a long heredoc in bash.
- Build in this worktree's own `target/`; never set `CARGO_TARGET_DIR` to a shared dir.
- `src/ui/app.rs` holds the struct, constructors and `impl eframe::App`; methods go to `src/ui/app/*.rs` by
  concern, tests to `src/ui/app/tests/*.rs`.
- Tests never touch the real data dir, the real OS keychain or a real vault file: use temp dirs and the
  existing seams (`trait Vault` in `src/store/secrets.rs`, `Keychain` fn pointers in `src/ui/app.rs`).
- Test servers: SQL Server 127.0.0.1:14330, Redis 127.0.0.1:16379, Elasticsearch 127.0.0.1:19200, password
  `Local_Test_9!`. Never port 1433. Live: prefix `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330
  MSSQL_TEST_PASSWORD='Local_Test_9!' REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379
  REDIS_TEST_PASSWORD='Local_Test_9!' ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!'`
  to `cargo test --test <live|live_redis|live_es|uat> -- --ignored --test-threads=1`.

## Acceptance criteria
- [ ] test: a Redis server that accepts TCP and never answers (local listener) gives the No answer message naming host, port and TLS off, not 'os error'
- [ ] test: Test connection and opening the connection show the same text for that server
- [ ] test: a refused login still shows the server's error text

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
# Y-10 review — test-coverage (r2)

New since r1: commit b1f2ba2 (SQL). `src/kv/worker.rs` and `src/es/worker.rs` are unchanged vs r1.

## r1 findings
- SQL mapping missing — FIXED in code (`no_answer_text`, `src/db/worker.rs`); existing `a_silent_server_times_out_the_connect` now asserts the exact text with host, port and seconds. Passes. Fine. (Minor: "within 0 s" pins sub-second truncation; harmless.)
- Redis TLS "on" branch untested — NOT fixed (`src/kv/worker.rs`, only `tls: false` asserted). A bug hardcoding "off" stays green.
- ES timeout mapping untested — NOT fixed (`src/es/worker.rs:537`, no test touches it). Scope names ES; a regression to raw ureq text goes unnoticed.
- Redis connect-timeout path / PING branch untested — not fixed; low value, not blocking.

## New defects from the fix
None.



