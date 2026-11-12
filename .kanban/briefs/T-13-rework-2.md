# T-13 — Patched tiberius: info messages, done counts, all errors

You implement card T-13 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/T-13-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
A-13 and F-15 were blocked: tiberius 0.13.0 drops `ReceivedToken::Info` and `Done*` (`src/tds/stream/query.rs` `QueryStream::poll_next`, `_ => continue`) and keeps only the first error (`src/tds/stream/token.rs` `get_error`). The owner accepts a small vendored patch. Copy the registry source (`~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tiberius-0.13.0/`) to `vendor/tiberius`, commit it pristine first, then patch. This card may edit `Cargo.toml` (patch section only).

## Constraints
Test servers: SQL Server 127.0.0.1:14330 (sa, `Local_Test_9!`). Never use port 1433.

## Working rules
- Commit after every step that compiles.
- Edit files with your edit/write tool, never with a long heredoc in bash.
- Build in this worktree's own `target/`.

## Boundaries
`vendor/tiberius/**`, `Cargo.toml` (`[patch.crates-io]`), `src/db/worker.rs` (only if the API change forces it), `tests/live.rs`, `.kanban/architecture.md` (Libraries row).

## Acceptance criteria
- [ ] a live test on 14330 (`tests/live.rs`): `PRINT 'hello'; SELECT 1; UPDATE ... ` on a temp table yields the info message, the row, and the done count, in order
- [ ] two errors in one batch are both reported
- [ ] the diff against upstream 0.13.0 is small and listed (report `git diff --stat` of the vendor dir against the pristine copy)
- [ ] all existing tests green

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
# T-13 review — test-coverage r1

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` green (1265 unit passed; live tests ignored without `MSSQL_TEST_*`, not run by this reviewer).

Covered:
- AC1 order (`info hello`, `metadata`, `row 1`, `count 1`, `count 3`, `end`): catches a dropped INFO, a dropped DONE count, reordering, and a count emitted without `DONE_COUNT` (the PRINT's and the batch-final DONE would show up as extra `count 0`).
- AC2 (`error first`, `error second`, `failed first`): catches keeping only the first error, and a changed final `Err`.
- `forward_to_metadata` stopping at messages (error-only batch → `simple_query` returns `Ok`): exercised end to end by the existing `an_error_in_the_second_batch_fails_the_query_and_stops_the_rest` (batch 2 fails before any token surfaces) and by `stream_items` itself.
- `collect_results` ignoring the new items: exercised by the catalog/health live paths (`into_first_result` on SELECTs that now carry a `RowCount`).

## Findings

- `vendor/tiberius/src/tds/stream/query.rs:438-443` — the `DoneInProc` and `DoneProc` arms of `RowCount` have no test: delete either arm and every test stays green. Both live tests run plain batches, which only send DONE. Why it matters: "Done* row counts" is in scope, and statements inside a procedure, `EXEC`, or `sp_executesql` (`client.query` with params) report their counts only through DONEINPROC/DONEPROC. Including DONEPROC can also produce a duplicate count for `EXEC proc` (DONEINPROC + DONEPROC); the implementer lists that as unchecked (`T-13-implement-r1.md`, Open). Add one live `stream_items` case, e.g. setup `CREATE PROCEDURE #bump AS UPDATE #counted SET n = n + 1;`, batch `EXEC #bump;`, and assert the exact item list. That pins the in-proc count and settles the double-count question before A-13 renders "n rows affected".



