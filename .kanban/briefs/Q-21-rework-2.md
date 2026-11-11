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


## Rework round 2: fix these review findings (your code is on this branch)

### architecture
# Q-21 review — architecture (r1)

Scope checked: `git diff build...HEAD` (9980a69). Files: `src/kv/protocol.rs`, `src/kv/worker.rs`, `src/kv/mod.rs` (+2 `pub mod`, as architecture.md:211), `src/db/protocol.rs` (+`KeysScanned`, `ScanFailed`), `tests/live_redis.rs`, `src/ui/session.rs` (two arms added to an exhaustive match: forced by the new variants, accepted). No `Cargo.toml`/`lib.rs` change. Public signatures match architecture.md:931-943. Threads: own `std::thread`, `std::sync::mpsc`, only shared state is the `cancel` flag. `cargo fmt --check`, `clippy -D warnings`, `cargo test` green.

## Findings

- `src/kv/worker.rs:298-299` — a failed or cancelled query returns `QueryFailed` without `report_context`. Script `SELECT 3` + `BADCMD` (or `SELECT 3` + a read-only refusal, or a cancel after the `SELECT`) leaves the session in db 3 while the UI still holds `DbKey { database: "0" }`: the next query, the key tree scan and history/favorites run against a database other than the one shown. `db::worker::query` reports context for every `Ended::Reported`, failed queries included (`src/db/worker.rs:371-374`); the Redis twin should match. Fix: send `QueryFailed`, then `report_context(open, uplink)`. Add a live test: `SELECT 1\nNOSUCHCMD` → `QueryFailed` then `ContextChanged(database: "1")`.
- `src/kv/worker.rs:49,63,114` — `connect_timeout` is threaded through `run` and `handle`, but `spawn` always passes `CONNECT_TIMEOUT` and no test calls `run` directly. Use the constant in `connect`. In `db::worker` the parameter exists because the reconnect-after-cancel needs it; here nothing does.




### test-coverage
# Q-21 review — test-coverage — round 1

Checks: `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` green (797 unit). Live suite on 16379 with `REDIS_TEST_PASSWORD='Local_Test_9!'`: 7/7 green.

## Findings

1. **src/kv/worker.rs:298-308 — SELECT followed by a failing line: no test, and the code gets it wrong.** `report_context` only runs after `QueryDone`; `SET a 1\nSELECT 3\nGET` ends in `QueryFailed`, the session sits in db 3, the UI still shows 0 and files the next query under the wrong DbKey. AC "`SELECT n` updates the context" covers this. Add a live test (SELECT then server error → `ContextChanged(database "3")` still arrives) and fix.

2. **src/kv/worker.rs:199-212 / tests — connect without the required password reports `Connected { server: "Redis" }`, not `ConnectFailed`; no test.** Seen live: with `REDIS_TEST_PASSWORD` unset, connect succeeded, `INFO` got `NOAUTH`, `server_version` swallowed it, and every later command failed with `NOAUTH`. AC: "failure → `ConnectFailed`". Add a live test with an empty/wrong password → `ConnectFailed`. The fix: let an `INFO` error reply (NOAUTH/WRONGPASS) fail the connect.

3. **tests/live_redis.rs — parse error → `QueryFailed`, rest skipped: untested.** No test sends an unterminated quote. Removing the `break` at worker.rs:250, or sending the line anyway, passes everything. Add: `SET k 1\nGET "oops\nSET k 2` → `QueryFailed`, one set for line 1, `k` still `1`.

4. **tests/live_redis.rs:264 — refusal "rest is skipped" untested.** The read-only tests use one-line scripts. A refusal that `continue`d instead of `break`ing passes. Add a multi-line script: `GET k\nSET k x\nGET k` on a read-only connection → one set, then `QueryFailed`. Same gap for a server error (test at :301 is one line too).

5. **tests/live_redis.rs:105 (`sets`) — `ResultStarted` and `QueryDone.total_rows` never asserted.** `sets` drops `ResultStarted`; no test reads `total_rows`. `total_rows = …` instead of `+=`, a missing `ResultStarted`, a wrong `set_index` or columns that don't match the rows all pass. AC: "`ResultStarted`/`Rows` per line and one `QueryDone` with the total rows". In the GET/HGETALL test, assert the event order (`ResultStarted{0}`, `Rows{0}`, `ResultStarted{1}`, `Rows{1}`, `QueryDone{total_rows: 3}`) and the columns.

6. **worker.rs:246 — blank lines inside a script untested.** Only `String::new()` without a connection (unit test :524). Add a blank or whitespace-only line mid-script to a live test: no set for it, no `set_index` gap, and no server error from an empty command.

7. **worker.rs:241 — cancel between lines: untested.** `execute_clears_the_cancel_flag_before_it_starts` runs without a connection, so it only catches a removed `store(false)`, never the check in the loop. Add a live test: a script of many `PING` lines, set `cancel` after the first `Rows`, expect `QueryFailed("cancelled")` with fewer sets than lines. Scan cancel (:323) is untested too.

8. **tests/live_redis.rs:351 — the scan test would pass with `MATCH` dropped or the prefix left unescaped.** The scratch db holds only the test's own keys, so an unfiltered `SCAN` returns the same three. Seed a sibling key outside the prefix (e.g. `…scan-of-a-prefix-x`) and, for escaping, scan a prefix holding `*` next to a key it must not match. `glob_escape` (:509) is a private-helper test that shows the string, not that `scan` uses it.

9. **worker.rs:339-340 — `complete: false` at the 10 000 limit untested.** `break true` on both arms passes. One `MSET` line with 10 001 keys under a prefix, then scan → `complete == false`, `keys.len() >= 10_000`; clean up with `UNLINK`/`DEL`.

10. **tests/live_redis.rs:25-37 — the live suite passes green with nothing tested.** `live_server()` returns `None` when `REDIS_TEST_PORT` is unset, and every test `return`s ok, so `--ignored` without env reports 7 passed. `tests/live.rs:41` panics when its env is missing; do the same here. A missing password should fail loudly, not as six unclear assertion failures (see 2).

11. **tests/live_redis.rs:198 — version and non-zero db on connect only weakly pinned.** `starts_with("Redis ")` passes for any parsed line. Add a unit test of `redis_version` on a sample `INFO server` reply (CRLF, `redis_version:7.2.4`, a `redis_git_sha1:` decoy). The connect test uses db 0 only, so a `ContextChanged` hard-coded to `"0"` passes. Connect with `db: 2`.

Not testable cheaply, no finding: the 30 s read timeout (worker.rs:197), `dedup` after a rehash (:347).




