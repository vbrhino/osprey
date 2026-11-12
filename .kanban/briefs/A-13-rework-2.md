# A-13 — Messages: PRINT, rows affected, every error

You implement card A-13 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/A-13-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Finding of the fresh-eyes review (2026-11-11), verified by the reviewer unless marked code-read:

Verified: `PRINT 'hello'; SELECT 1` returns the row only; after a write under the override the UI shows rows=0 (`src/db/worker.rs:~793-840`).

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
`src/db/protocol.rs`, `src/db/worker.rs`, `src/ui/tabs.rs`, `src/ui/app/**`, `tests/live.rs`.

## Acceptance criteria
- [ ] live: `PRINT 'hello'; SELECT 1` shows `hello` in Messages
- [ ] live: an UPDATE under the override shows `n rows affected`
- [ ] two errors in one batch both show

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

## Overseer steer (2026-11-12, round 2)
T-13 (vendored tiberius with info messages, done counts and all errors) is merged on `build`. Run
`git merge build` first and keep both sides on conflicts. The event and tab signatures are now in
`.kanban/architecture.md`, section "Messages". Then finish the card.


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
# A-13 review r1 — test-coverage

`cargo test -q` passes (live tests are `#[ignore]`, not run here).

Findings:

- src/ui/tabs.rs:374 — `messages.clear()` on a new run has no test. If it regresses, the Messages of the previous run stay and mix with the new run's. Add a test: fill messages, start a new run in the tab, assert empty. Same shape as the existing `sets`/`plans` clear.
- src/ui/app/events.rs:288-293 — the `QueryFailed` fallback has only its dedupe half tested (error already filed by `BatchError`). The branch "driver error without a preceding `BatchError`" (a connection loss, say) is untested. Deleting the fallback would leave every test green and a failed query would show an empty Messages tab. Add a test: `QueryFailed` alone leaves `[Error(msg)]`.
- src/ui/app/events.rs:183-194 / `note` — stale or foreign events are not covered. The test checks the wrong tab on screen, but not an event whose `query_id` is not running (an old query, after cancel or rerun), nor one for another profile. A `note` that ignores `running()` would still pass. Add one case: an `Info` with a stale `query_id` is dropped.
- src/ui/app/view.rs:243 (`result_slots`) — the pure slot builder has no test for the Messages slot: shown when `messages` is non-empty, absent otherwise, and ordered after Plan and before Details. The AC "shows `hello` in Messages" depends on this gate; a flipped condition would hide the tab and no test fails (live tests assert events only, not the UI).
- tests/live.rs:1201-1266 — the live tests assert worker events only, not that the UI receives them. That is acceptable given the unit test, but nothing links the two. The "rows affected" text (`format!("{rows} rows affected")`, view.rs `show_messages`) is untested, and not unit-testable without extracting a pure formatter. Optional: extract `fn message_text(&TabMessage) -> String` and test it ("1 rows affected" wording included).
- tests/live.rs:1259 (`every_error_of_a_batch_reaches_the_ui`) — asserts `errors.len() == 2` over `messages_of`, which also counts Info/rows events. Safe for this SQL, but it would not catch a worker that emits the first error twice and drops the second, since only `[0]` and `[1]` contents are checked. Low risk; ok.

The first three can break behaviour silently, so they are the real gaps. The slot test is the fourth.




