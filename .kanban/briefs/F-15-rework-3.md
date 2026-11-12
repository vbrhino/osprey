# F-15 — STATISTICS IO/TIME summary

You implement card F-15 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/F-15-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Editor helpers (section `DBA tools, diagnostics, editor and grid helpers` of `.kanban/architecture.md`).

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
`src/sql/` (pure parser), `src/db/worker.rs` (info messages), `src/ui/app/**`, `src/ui/editor.rs`.

## Acceptance criteria
- [ ] a two-table join shows two rows plus totals (parser tested on English messages)
- [ ] raw messages stay available; non-English messages fall back to raw text
- [ ] toggle off sends no `SET`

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
# F-15 review — test-coverage (r2)

`cargo test -q`: green (1338 passed). Status of r1 findings:

1. FIXED — the `Kind::Mssql` guard moved out; run.rs now sends the flag, the toggle test covers off/on/off with the script untouched. Non-MSSQL kinds ignore the flag (Kv backend), so no new defect.
2. FIXED — English case asserts `messages == [ENGLISH]`.
3. PARTLY — unknown `query_id` is covered (`messages_of_another_query_are_dropped`). Still untested: a Messages event for a query on a NON-active tab must not switch `app.tab` (`on_screen` in src/ui/app/messages.rs:17). Dropping that check passes all tests and hijacks the user's tab.
4. FIXED — `a_new_run_clears_the_messages`.
5. FIXED — "no messages: no tab" asserted; present case is reached through the tab selection test.
6. FIXED — sum of several time blocks, missing counters, `#tmp`, counterless table line.
7. NOT FIXED, minor — English table line + German time line (partial parse) not covered. Not blocking.
8. PARTLY — worker now has a live test (`tests/live.rs`, ignored) for Messages emitted on a statistics run and none on a plain run. Still untested: `Collected::push_message` byte cap (src/db/worker.rs, `MESSAGES_LIMIT`, `<=` boundary): pure, one unit test (drop a message that would pass the limit, keep a later smaller one or not — pin the behaviour). A flipped `<=`/`>` or a missing `bytes +=` passes today.
9. OK — gate.rs assertion change is needed because the test app has an MSSQL link by default (IO/Time checkbox draws); the override assertion still covers its purpose. No defect.
10. MOOT — `with_statistics` removed; script asserted unchanged incl. `-- x`.

Open (rework): #3 non-active-tab case, #8 `push_message` cap unit test.



