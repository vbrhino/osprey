# A-16 — ES console parity

You implement card A-16 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/A-16-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Finding of the fresh-eyes review (2026-11-11), verified by the reviewer unless marked code-read:

Verified: Cyrillic paths are sent raw (mojibake), `"""` gives `x_content_parse_exception`, indented lines fail; counts are N+1 sequential (`src/es/worker.rs`, `src/es/console.rs:60-67`).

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
`src/es/*`, `tests/live_es.rs`.

## Acceptance criteria
- [ ] live: `GET /индекс/_search` reaches the index name intact (create a test index)
- [ ] test: a body with `"""multi
line"""` parses
- [ ] test: `  GET /_cat/health` is a request line
- [ ] test: list_indices sends one count request for N indices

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
# A-16 review: test-coverage r1

`cargo test -q` passes. Findings:

- src/es/worker.rs:573 (`encode_non_ascii`) — only exercised by the `#[ignore]` live test. A regression (e.g. encoding in `send` removed, or `%` / ASCII bytes double-encoded) passes the default suite. Add a mock-server test that runs `GET /индекс/_search` and asserts the request line is `GET /%D0%B8%D0%BD%D0%B4%D0%B5%D0%BA%D1%81/_search HTTP/1.1`, plus a case that `/a%20b?x=1` stays untouched.
- src/es/worker.rs:~1136 — the list_indices test checks the request line but not the body. `size` = N (the `limit`) is what makes one call cover N indices; hardcoding the default 10 would pass and truncate counts for >10 indices. Assert the body contains `"size":2` (and `_index` terms).
- src/es/worker.rs `top_level_docs` — `limit == 0` early return (no request when no indices are listed) is untested; a regression would send a `size:0` terms agg for an empty cluster.
- src/es/console.rs `quoted_literals` / `literal_open_after` — the single test covers one happy path. Untested edge cases where the two diverge or break the parse:
  - unterminated `"""` (must not swallow later requests silently or panic; define the result);
  - `"""` inside a normal JSON string (`"a\"\"\"b"`, `"x\"\"\"y"`), which `literal_open_after` counts but `quoted_literals` skips;
  - two literals on one line;
  - a literal containing `"` or `\` (JSON escaping through `serde_json::to_string`);
  - a literal at body start/end, and `"""` on a request's first body line.
  The line-parity scan and the byte scan are separate implementations of the same state; a mismatch splits or merges requests. Add 2–3 small tests.
- src/es/console.rs, the triple-quote test — the AC example `"""multi\nline"""` (plain, no request-like or comment-like line inside) is covered only indirectly via the combined test. Acceptable, but a minimal AC-shaped test would pin it separately from the "GET inside literal" behaviour.
- src/es/console.rs, the indented-line test — missing the opposite edge: a body line that starts with a method word and is indented, inside JSON (`{"a":\n  GET /x}` is not valid JSON anyway), and an indented comment (`  # c`). Check that `  # c` is still a comment; the old column-0 rule is gone and no test pins the interaction.
- Scope items "per-request timeout setting and cancel that aborts the socket" have no code or tests in this diff. They are not named in the acceptance criteria, so not a defect here; noted for completeness.




