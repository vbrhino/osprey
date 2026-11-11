# Q-21 — implement report (r3)

Branch `kanban/Q-21`, commit `e8b1e6e` (on top of r2 `dfdea11`, r1 `9980a69`).

## Files

| File | Change |
| --- | --- |
| `src/kv/worker.rs` | only a refused login ends the connect; other `INFO` errors leave a connection without a version |
| `tests/live_redis.rs` | `live_server()`/`connected()` no longer return `Option` — missing env panics; new ACL live test (14 → 15) |

## Findings fixed

**A — any `INFO` error failed the connect, NOPERM included (`src/kv/worker.rs:196-216`).**
`server_version` now branches on the error:

```rust
Err(error) if refused_login(&error) => Err(error_text(&error)),   // NOAUTH / WRONGPASS
Err(_) => Ok(UNVERSIONED.to_owned()),                             // NOPERM and friends
```

with `refused_login` = `error.kind() == ErrorKind::AuthenticationFailed || matches!(error.code(), Some("NOAUTH") | Some("WRONGPASS"))`. A `+@read` ACL account connects as `Connected { server: "Redis" }` and reads normally; the wrong-password path is unchanged.

Live: `an_account_that_may_not_run_info_still_connects` — the admin connection runs `ACL SETUSER mssql-ui-test-reader on >secret ~* -@all +@read`, a worker connects as that user, the test asserts `Connected` with exactly `Redis` (no version, `INFO` is `@slow @dangerous`) and that `GET` of a seeded key still returns its value, then `ACL DELUSER` and deletes the key.

**Round-1 #10, carried — the live suite was green with nothing tested.** `live_server()` now `expect`s `REDIS_TEST_PORT` (as it already did for `REDIS_TEST_PASSWORD`), so it returns `KvConfig` instead of `Option`; `connected()` returns `KvHandle`; every test dropped its `let Some(..) else { return }`. Checked: `cargo test --test live_redis -- --ignored` with no env now panics in every test (`REDIS_TEST_PORT names the scratch Redis server these tests run against`) instead of reporting `15 passed … finished in 0.00s`.

This overrides the standing brief's line "skipping (return early) when `REDIS_TEST_PORT` is unset" — the test-coverage reviewer raised it in both rounds and the round-3 fix list asks for `expect`. If the skip is wanted back, the brief and the reviewer need to be brought in line; the code follows the review.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy exit 0, no warnings; `cargo test -q` → `796 passed; 0 failed; 5 ignored` (lib), `2 passed` (example), 43 + 15 live tests ignored.

```
REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' cargo test --test live_redis -- --ignored
```

→ `15 passed; 0 failed`, run three times in a row.

## Left open

- The 30 s read timeout is still untested: it needs a server that accepts the connection and then stalls.
- `dedup` after a rehash is untested (agreed not cheaply testable in r1).
- UI wiring out of scope: `Backend::Kv(KvHandle)` and the key tree (Q-22, Q-24); the app still ignores the two new events.
- Environment hazard from r2 unchanged: `.cargo/config.toml` pins one `target-dir` shared by ~90 worktrees, so cargo can link another worktree's `libmssql_ui` and fail with "could not find `protocol` in `kv`". `cargo clean -p mssql-ui` before the run clears it; a per-worktree target dir would prevent it.

KANBAN-DONE Q-21
