# Q-21 review — test-coverage — round 3

Checks: fmt, clippy `-D warnings`, `cargo test -q` green (796 unit). Live on 16379 with env: 15/15 green. Without env: 15/15 fail (expected).

## Round-2 findings

| # | Status |
|---|---|
| #10 live suite green with nothing tested | fixed: `live_server` `expect`s port and password |
| A `NOPERM` on `INFO` refused the connect | fixed (worker.rs `refused_login`) + `an_account_that_may_not_run_info_still_connects` |

## Findings

- **src/kv/worker.rs `server_version` / `refused_login` — the `NOAUTH` arm has no test. That arm is exactly the round-1 #2 bug.** With a password in the URL, redis-rs sends `AUTH` during the handshake, so `a_wrong_password_ends_the_connect` fails in `get_connection_with_timeout`, before `INFO`. With no password against a server that needs one, `INFO` gets `NOAUTH`, and only `refused_login` stops it becoming `Connected { server: "Redis" }`, which is what I saw in round 1. Change `refused_login` to return `false` and all 15 live tests still pass. Add a live test: `KvConfig { password: String::new(), ..live_server() }` → `ConnectFailed` whose message contains `NOAUTH`.
- tests/live_redis.rs:58 — the doc comment still says "None when no server was named"; `connected` no longer returns an `Option`. Trivial; fix with the test above.

VERDICT: rework

KANBAN-DONE Q-21
