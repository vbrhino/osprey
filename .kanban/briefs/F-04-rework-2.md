# F-04 — Diagnostics: Redis slow log, clients, command stats

You implement card F-04 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/F-04-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Redis diagnostics on the F-01 library.

## Constraints
- Test servers: SQL Server 127.0.0.1:14330 (sa), Redis 127.0.0.1:16379, Elasticsearch 127.0.0.1:19200 (elastic),
password `Local_Test_9!`. Never use port 1433 (a tunnel to a client's server), 6379 or 9200. Seed data:
`examples/seed_fixtures.rs` (demo_shop, shop:*, shop-*).
- Live and UAT runs: prefix `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!'` to `cargo test --test <live|live_redis|live_es|uat> -- --ignored --test-threads=1`.

## Working rules
- Commit after every step that compiles (`git add -A && git commit -m "<id>: <step>"`).
- Edit files with your edit/write tool, never with a long heredoc in bash.
- Build in this worktree's own `target/`; never set `CARGO_TARGET_DIR` to a shared dir.
- `src/ui/app.rs` holds the struct, constructors and `impl eframe::App`; methods go to `src/ui/app/*.rs` by
  concern, tests to `src/ui/app/tests/*.rs`.

## Boundaries
`diagnostics/redis/*`, `src/kv/reply.rs`, `tests/live_redis.rs`.

## Acceptance criteria
- [ ] slow log: id, time, duration µs, command, client; `CLIENT LIST` → one row per client with its `key=value` fields as columns; `INFO commandstats` → command, calls, usec, usec per call
- [ ] the slow-log threshold (`CONFIG GET slowlog-log-slower-than`) is a second set
- [ ] runs on a read-only profile without override; live test on 16379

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

### code-guidelines
# F-04 review — code-guidelines, round 1

fmt, clippy `-D warnings`, `cargo test -q`: clean.

- src/kv/reply.rs:~262 `write_utc` — hand-rolled civil-from-days (magic 719_468/146_097…) while `chrono` is already a dependency (`ui/history.rs:203` uses `DateTime::from_timestamp_millis`). Use `chrono::DateTime::from_timestamp(seconds, 0)` + `format("%Y-%m-%d %H:%M:%S")` inside the cell closure; deletes ~20 lines of error-prone date math. Its `-> bool` is always `true` (dead return); an out-of-range stamp should give NULL, which chrono's `Option` gives for free.
- src/kv/reply.rs slowlog `client` closure — two `String::new()` allocations per row, then a copy via `push_str`. Write straight into `out` (`write_value(out, addr)`, then the name into a reused/borrowed buffer or only when non-empty); per-row allocation on a 128-row hot-ish path is needless.
- src/kv/reply.rs slowlog `parts` — `match … { Value::Array(parts) => parts, _ => &[] }` and `seconds` match: use `let Value::Array(parts) = entry else { &[] }`-style or `if let`; minor.
- src/kv/reply.rs:15-18 and src/engine/mod.rs:112 — doc comments not wrapped (>100 cols; rustfmt does not reflow comments). Rewrap.
- src/kv/worker.rs:438 and src/engine/mod.rs `check_kv_script` — `#`-comment skipping duplicated in two places; a comment predicate shared with `parse_line` would keep gate and executor from drifting.




