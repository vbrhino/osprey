# Q-21 — implement report (r4)

Branch `kanban/Q-21`, commit `6a0f17a` (on top of r3 `e8b1e6e`). Implementation untouched; only the two steer items.

## Files

| File | Change |
| --- | --- |
| `tests/live_redis.rs` | new live test `a_missing_password_ends_the_connect` (15 → 16); doc comment of `connected()` no longer promises an `Option` |

## Steer items

**1 — live test for a login with no password (`tests/live_redis.rs:315-338`).**
`KvConfig { password: String::new(), ..live_server() }` → `url()` carries no userinfo, so no `AUTH` is sent and the server refuses the worker's first command with `NOAUTH Authentication required.`. The test asserts the first event is `ConnectFailed` and that its message contains `NOAUTH`.

This is a different branch of `refused_login` than `a_wrong_password_ends_the_connect`: a wrong password is refused by `AUTH` during connection setup and arrives as `ErrorKind::AuthenticationFailed`; a missing password is refused by the first command and arrives as error code `NOAUTH` with kind `Server`.

Mutation check — `refused_login` replaced by `false`, single test run:

```
thread 'a_missing_password_ends_the_connect' panicked at tests/live_redis.rs:333:9:
the server asked for a password and the UI was told Connected { server: "Redis" }
test result: FAILED. 0 passed; 1 failed
```

`src/kv/worker.rs` restored from git right after; the commit contains only the test file.

**2 — doc comment (`tests/live_redis.rs:58`).** Now: "A Redis thread with a live connection, set up as asked. A connect that fails is a failing test: these tests only run against a server that was named." — matching `connected() -> KvHandle`.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy exit 0, no warnings; `cargo test -q` → `796 passed; 0 failed; 5 ignored` (lib), `2 passed` (example), 43 + 16 live tests ignored. Log: `.kanban-out/Q-21-verify.log`.

```
REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' cargo test --test live_redis -- --ignored
```

→ `16 passed; 0 failed` (container `mssql-ui-redis`, `127.0.0.1:16379`).

## Left open

- The 30 s read timeout is still untested: it needs a server that accepts the connection and then stalls.
- `dedup` after a rehash is untested (agreed not cheaply testable in r1).
- UI wiring out of scope: `Backend::Kv(KvHandle)` and the key tree (Q-22, Q-24); the app still ignores the two new events.
- Environment hazard from r2 unchanged: `.cargo/config.toml` pins one `target-dir` shared by ~90 worktrees, so cargo can link another worktree's `libmssql_ui` and fail with "could not find `worker` in `kv`" — it happened again at the first clippy run of this round. `cargo clean -p mssql-ui` before the run clears it; a per-worktree target dir would prevent it.

KANBAN-DONE Q-21
