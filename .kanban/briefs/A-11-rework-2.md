# A-11 — Tree and catalog are not bent by session SET state

You implement card A-11 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/A-11-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Finding of the fresh-eyes review (2026-11-11), verified by the reviewer unless marked code-read:

Verified: after `SET ROWCOUNT 2` the explorer lists 2 of 6 databases; after `SET SHOWPLAN_XML ON` it returns 0 items (`src/sql/readonly.rs:79-99`, `src/db/worker.rs:245,290`).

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
`src/db/worker.rs`, `src/db/catalog.rs`, `src/ui/app/**`, `tests/live.rs`.

## Acceptance criteria
- [ ] live: after `SET ROWCOUNT 2` the explorer lists every database
- [ ] live: after `SET SHOWPLAN_XML ON` the explorer still lists, and the chip shows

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
# A-11 review — test-coverage (r1)

Checked: `git diff build...HEAD`. Unit test `the_chip_follows_the_last_set_of_each_option` and the two live tests read well; the criteria's happy paths are covered. Gaps:

- src/ui/link.rs:~290 (tests) — `SessionSet::apply` edge cases untested: `SHOWPLAN_ALL` / `SHOWPLAN_TEXT`, `SET ROWCOUNT 0` mixed with other statements in one batch, tokenize error leaves state unchanged, `SET ROWCOUNT @n` (variable, no Number token → chip stays stale), `SET` inside a comment or string. Any of these can show a chip that lies; the one test covers only the straight path.
- src/ui/app/run.rs:334 — the wiring `link.session_set.apply(&sql)` on run has no test. Deleting the call fails nothing, so the chip would never show and no test would notice. Needs an app-level test (run `SET ROWCOUNT 2` → `active_link().session_set.chip()` is `Some`), in the style of src/ui/app/tests.
- src/ui/app/view.rs:712 — chip drawing is `show*`-exempt, but nothing pins that the chip is per active link (second link without SET shows none); covered only if the run.rs test above also checks a second link.
- src/db/worker.rs:337-345 — the reader's `USE <db>` tracking (reader follows `connection.context`) has no test. A regression where the reader stays in the first database would make the catalog/definition/children reads show the wrong database after the user switches; no live test switches database and then explores.
- src/db/worker.rs:~357 `forget_failed_reader` — the reset-on-failure path (next read opens a fresh reader) has no test; a broken reader after a failed read would fail all later explorer reads.
- tests/live.rs — completion `Catalog` and `Health` reads were moved to the reader too (scope: "explorer, catalog, completion, health") but only the explorer is tested under `SET ROWCOUNT`/`SHOWPLAN_XML`. A regression back to `connection.client` for `Command::Catalog` / `Command::Health` / `Definition` passes all tests. Add live tests: catalog object count under `SET ROWCOUNT 2`; health ok under `SET SHOWPLAN_XML ON`. (Catalog under ROWCOUNT is the most likely silent one.)
- tests/live.rs showplan test — does not assert the SET reached the main session (comment says it "must still reach the server"); e.g. a follow-up `select` on the main connection returning a plan rather than rows. Without it, a regression swallowing the SET passes.
- TEXTSIZE (scope line) — no test that a `SET TEXTSIZE` on the session leaves a long definition/catalog read untruncated.
- Cancel/reopen (worker.rs:688-705) resets server session options but `session_set` is not cleared: chip stays after a cancel-reopen. Neither behaviour nor a test exists; at minimum a test fixes the intended behaviour.



