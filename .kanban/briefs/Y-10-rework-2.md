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


## Rework round 2: fix these review findings (your code is on this branch)

### architecture
# Y-10 review — architecture, round 1

Checked: `git diff build...HEAD` (src/kv/worker.rs, src/es/worker.rs). fmt/clippy/test clean (1548 pass).

Findings:
- src/db/worker.rs:38,413,472,966 — SQL timeouts untouched; still the bare "connect timeout" with no host, port, seconds — scope says "same mapping for SQL and ES timeouts"; the SQL user gets no host/port/seconds. Gap in card scope (not in the three ACs).
- src/es/worker.rs:536-543 — ES message names `base_url` and seconds but not host/port separately, and has no "Check ..." hint; it also only covers `ureq::Error::Timeout` in `send`, with no test — scope asks for host, port, seconds and "what to check"; untested new branch.
- src/kv/worker.rs:452 `connect_text` — the TLS hint hardcodes "Azure Cache for Redis needs TLS on port 6380" for every host — misleading for non-Azure servers; low severity, taste.
- src/kv/worker.rs:379-410 — `test_connect_within`/`connect_within` add duration parameters only so tests can use short budgets; two thin wrappers each. Acceptable: no trait/generic bloat, threading untouched (sync, DB thread owns the client, no new channels). No change needed.
- Files touched stay within scope (no Cargo.toml, lib.rs, mod.rs). Test/open share `connect_within`, so wording is identical by construction.





### test-coverage
# Y-10 review — test-coverage (r1)

Ran the new tests (`a_silent…`, `a_refused…`): pass.

## Acceptance criteria
- AC1 (silent server → "No answer… host, port, TLS off", no 'os error'): covered by `a_silent_server_gets_the_same_no_answer_text_from_test_and_connect` (exact-text assert, `src/kv/worker.rs` ~1008).
- AC2 (Test and open show same text): covered in the same test via `tested == opened`.
- AC3 (refused login keeps server text): covered by `a_refused_login_keeps_the_servers_text` (~1030).

## Findings
- src/kv/worker.rs ~1008 — TLS "on" branch of `connect_text` untested; only `tls: false` asserted. A bug hardcoding "off" or inverting the flag in `connect_text` stays green on the "on" side. Add a unit test on `connect_text` with `tls: true` (needs a timeout `RedisError`, or split the TLS label into a pure helper and test that).
- src/kv/worker.rs ~393/409 — `get_connection_with_timeout` mapping (`connect_text(cfg, connect_timeout, …)`) has no test. The silent listener only exercises the read-timeout path (INFO). A blackholed host (connect timeout) could regress to 'os error' unnoticed. Weak but acceptable if a non-routable address test is judged flaky; at least say so.
- src/kv/worker.rs `test_connect_within` PING branch (`connect_text` on PING) — unreachable in the silent test (fails earlier at INFO); untested. Low value.
- src/es/worker.rs ~536 — new ES `ureq::Error::Timeout` mapping has no test. Scope says "same mapping for … ES timeouts"; a regression to the raw ureq text would not be caught. A silent local listener against `send` would test it.
- SQL — scope lists "same mapping for SQL"; the diff touches no SQL code and no SQL test. Either implementation or an explicit descope is missing; no test either way.
- ES message differs from the Redis one (no seconds/host:port form, no TLS hint); no test pins the intended wording.

## Test quality
- Both new tests catch plausible bugs (not-a-timeout misclassification, divergent Test/open text). The `repeat(4)` NOAUTH pipelining trick is slightly brittle against client changes but ok.
- Timing: silent test takes ~1–2 s real wait (budget 1 s ×2 calls); acceptable.



