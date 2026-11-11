# Q-21 — Redis worker thread

You implement card Q-21 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/Q-21-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Implement `src/kv/protocol.rs` and `src/kv/worker.rs` as in the section `Connections, table tabs, look, Redis` of `.kanban/architecture.md`; add the two `Event` variants.

## Constraints
- Mirror `src/db/worker.rs` (thread loop, `notify` after every send, handle shape) but sync: `redis::Client::open(url)`,
  `get_connection_with_timeout`, `redis::cmd(..).arg(..).query::<redis::Value>(&mut con)`, `redis::pipe()`.
  API source of truth: `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/redis-1.8.1/src/`.
- Glob-escape the prefix for MATCH (`*`, `?`, `[`, `]`, `\` get a backslash).
- New `Event` variants: elsewhere only the compile fix the signature change forces (callers, struct literals, test helpers) (exhaustive matches in the app ignore them for now).

## Live tests
Live tests for Redis go in `tests/live_redis.rs`, `#[ignore]`, reading `REDIS_TEST_HOST`, `REDIS_TEST_PORT`,
`REDIS_TEST_PASSWORD`, skipping (return early) when `REDIS_TEST_PORT` is unset. Each test uses its own key
prefix `mssql-ui-test:<test name>:` and deletes its keys at the end. Never use port 6379. Run them with:
```
REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' cargo test --test live_redis -- --ignored
```

## Boundaries
`src/kv/**`, `src/db/protocol.rs` (two variants), `tests/live_redis.rs`, elsewhere only the compile fix the signature change forces (callers, struct literals, test helpers).

## Acceptance criteria
- [ ] `KvConfig::from_conn`: database empty → 0, a number 0–15 → that db, else Err; `url()` is `redis://` or `rediss://` (tls) with user and password percent-encoded, `#insecure` when insecure; `Debug` never prints the password (tested)
- [ ] Connect → `Connected { server: "Redis <version>" }` (from `INFO server`) and `ContextChanged(DbKey { server_name: "redis://host:port", database: "<db>" })`; failure → `ConnectFailed`
- [ ] Execute runs each non-empty line: parse error or read-only refusal → `QueryFailed` and the rest is skipped; else `ResultStarted`/`Rows` (shaped) per line and one `QueryDone` with the total rows; a server error reply → `QueryFailed` with its text
- [ ] `allow_write: true` skips the read-only check for that one Execute; `SELECT n` updates the context
- [ ] Scan: `SCAN` with `MATCH <escaped prefix>*` and `COUNT 1000` until 10 000 keys or cursor 0, `TYPE` per key pipelined, → `KeysScanned { keys sorted, complete: cursor reached 0 }`; failure → `ScanFailed`
- [ ] the cancel flag is checked between lines; read timeout 30 s on the connection
- [ ] live tests (16379): connect, GET/HGETALL shaped, read-only refuses SET and the key is unchanged, override allows one SET, scan of a prefix with 3 keys returns them with types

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
# Q-21 review — test-coverage — round 2

Checks: fmt, clippy `-D warnings`, `cargo test -q` green (796 unit). Live on 16379 with password: 14/14 green.

## Round-1 findings

| # | Status |
|---|---|
| 1 SELECT then failure → context | fixed (worker.rs:295-304) + `a_failing_line_after_a_select_still_reports_the_database` |
| 2 wrong password → ConnectFailed | fixed + `a_wrong_password_ends_the_connect` — but see new finding A |
| 3 parse error skips rest | fixed (live_redis.rs:353) |
| 4 refusal / server error skips rest | fixed (:384, :419) |
| 5 ResultStarted, set_index, total_rows | fixed via `outline` (:331-344) |
| 6 blank lines mid-script | fixed (:334) |
| 7 cancel between lines, scan cancel | fixed (:541, :588) |
| 8 MATCH / escaping | fixed (sibling key :645, glob prefix :682); private-helper test dropped |
| 9 `complete: false` at limit | fixed (:713) |
| 10 live suite green with nothing tested | **not fixed** |
| 11 version / non-zero db | fixed (version compared with an independent `INFO`, db 2) |

## Findings

- **tests/live_redis.rs:40-43 — round-1 #10 still open.** With no env, `cargo test --test live_redis -- --ignored` reports `14 passed … finished in 0.00s` (checked). Unset `REDIS_TEST_PORT` still skips silently. Only a missing password panics, and only when a port is set. `tests/live.rs` panics on missing env. Do the same: `expect` on `REDIS_TEST_PORT`, as on the password.

- **A (new, from fix 2) — src/kv/worker.rs:199-208 — any error reply to `INFO` now fails the connect, NOPERM included.** `INFO` is in ACL categories `@slow @dangerous`, not `@read`. An ACL user limited to `+@read` is the natural account for a read-only profile, and it gets `NOPERM` and cannot connect at all, although every read command would work. Fail only on auth errors (`NOAUTH`/`WRONGPASS`, i.e. `ErrorKind::AuthenticationFailed` or those codes). Keep `NOPERM` as "Redis" without a version. Test: a live test that makes `ACL SETUSER mssql-ui-test-reader on >pw ~* -@all +@read` and connects as it → `Connected { server: "Redis" }`, then deletes the user. The wrong-password test stays as is.




