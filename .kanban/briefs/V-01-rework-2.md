# V-01 — Row limit: the SQL worker pauses at the allowance

You implement card V-01 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/V-01-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
The pause mechanism of the section `Row limit` of `.kanban/architecture.md`. The cancel flag is the model for the shared atomic.

## Constraints
- Test servers: SQL Server 127.0.0.1:14330 (sa, `Local_Test_9!`). Never use port 1433. Live: `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' cargo test --test live -- --ignored --test-threads=1`.

## Working rules
- Commit after every step that compiles.
- Edit files with your edit/write tool, never with a long heredoc in bash.
- Build in this worktree's own `target/`.

## Boundaries
`src/db/worker.rs`, `src/db/protocol.rs`, `src/ui/link.rs` (handle field), one arm in the app, `tests/live.rs`.

## Acceptance criteria
- [ ] live: with allowance 1000, a 50 000-row SELECT sends 1000 rows and `Paused { rows: 1000 }`, then nothing; raising the allowance to 2000 resumes and pauses at 2000; lifting it finishes with `QueryDone` and 50 000 rows in total
- [ ] live: cancel while paused ends the query with the rows kept (`QueryFailed`/cancel status as today) and the connection runs the next query
- [ ] rows already batched are flushed before `Paused`; the pause does not block the worker's other channels beyond this query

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
# V-01 review — test-coverage, round 1

I ran the two new live tests against 127.0.0.1:14330 and both passed. I did not mutate the code; the mutations below are reasoned from the diff.

What the tests cover:
- `tests/live.rs:1521` covers AC1: pause at the allowance, silence while paused, resume, run to the end, 50 000 rows in total. It also checks the flush before `Paused`: `rows_in(first) == 1000` fails if the batched rows stay in the batcher.
- `tests/live.rs:1580` covers AC2: cancel while paused, the rows are kept, the next query runs.

## Findings

- `src/db/worker.rs:1377-1379`: the exactly-the-allowance case is not tested.
  - The code comment claims "a result of exactly the allowance ends without a pause", but no test exercises it.
  - Plausible bug: moving the check to after `progress.rows += 1` (pause after the last allowed row) still passes `a_query_pauses_at_its_allowance…`. A `SELECT TOP 1000` with allowance 1000 would then hang in `Paused` instead of sending `QueryDone`.
  - Add a live test: allowance 1000, `TOP 1000` → `QueryDone { total_rows: 1000 }` and no `Paused`.

- `src/db/worker.rs:1434-1440` (`Progress`, rows counted across sets and batches): nothing tests counting across sets or batches.
  - Both tests run one set in one batch.
  - Plausible bug: a per-batch or per-set counter, which is how this code read before the change, still passes every test. A multi-statement script would then read up to N × the allowance.
  - Add a live test: allowance 1000, `SELECT TOP 600 …; SELECT TOP 600 …` (and/or across `GO`) → `Paused { rows: 1000 }` with 600 + 400 rows, and 1200 in total after lifting the allowance.

- `src/db/worker.rs:1363` (plan rows are not counted against the allowance): untested. This is minor and optional.
  - Plausible bug: counting plan XML rows would pause a statistics run early or emit a wrong `rows`.
  - A run with `statistics: true` and an allowance just above the data rows that ends in `QueryDone` would catch it.



