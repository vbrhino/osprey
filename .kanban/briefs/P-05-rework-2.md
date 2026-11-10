# P-05 — Worker: single-use override and query cancel

You implement card P-05 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/P-05-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
In `src/db/worker.rs`: honour `allow_write` and implement cancel as `.kanban/architecture.md` (Threads)
describes.

## Constraints
- Keep the `ConnConfig` of the open connection (password included) in the private connection state; it
  never leaves the DB thread and is never formatted.
- Poll: wrap each `try_next()` in `tokio::time::timeout(Duration::from_millis(50), ..)`; on elapsed, check
  `cancel.load(Ordering::Relaxed)`; dropping the `TryNext` future is safe because the stream keeps its
  state. Same around the first `simple_query` await.
- `WAITFOR` is refused by the gate: the live cancel test uses a connection with `read_only: false`.
Live tests (`tests/live.rs`, `#[ignore]`) read `MSSQL_TEST_HOST`, `MSSQL_TEST_PORT`, `MSSQL_TEST_PASSWORD`
(user `sa`), like the existing ones. You may not run them; the overseer does.

## Pointers
- `src/db/worker.rs` (N-08's connection state, execute, backstop), `tests/live.rs`.

## Boundaries
`src/db/worker.rs`, `tests/live.rs`.

## Acceptance criteria
- [ ] `Execute { allow_write: true }` on a read-only connection skips the gate and the backstop transaction for that command only; the next `Execute` without it is gated again (live: `SELECT 1 AS x INTO #t` succeeds with it, fails without it)
- [ ] `allow_write` on a connection that is not read-only changes nothing
- [ ] the cancel flag is cleared at the start of each `Execute`
- [ ] while a query streams or waits for its first row, a set flag is seen within ~100 ms: the stream and client are dropped, the worker reconnects with the kept config, re-runs `USE` of the database it was in, sends `QueryFailed { message: "cancelled" }`, then `ContextChanged` if the key differs from before (live: `WAITFOR DELAY '00:00:30'; SELECT 1` on a non-read-only connection is cancelled in < 2 s and a following `SELECT DB_NAME()` runs in the same database)
- [ ] a failed reconnect after cancel sends `QueryFailed("cancelled")` then `Disconnected`
- [ ] rows already sent before the cancel stay sent (the UI keeps them)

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
# P-05 review — code-guidelines (r1)

Scope: `git diff build...HEAD` (`src/db/worker.rs`, `tests/live.rs`). `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` green (276 unit passed, live ignored).

## Findings

- `src/db/worker.rs:543-559` — `execute` drops the `bool` of both final `send(..)` calls and returns `Ended::Reported` regardless; before this card that `false` ended the DB thread. Now a UI that dropped its receiver still gets a context query run against the server (`report_context`, line 213), and the "false means the UI dropped its receiver" contract every other path keeps is silently broken (the one other discarded `send`, line 99, is marked `// Deliberate:`). The two arms are also near-duplicates. Fix: build the event in the `match`, then `if send(events, notify, event) { Ended::Reported } else { Ended::Gone }`.
- `src/db/worker.rs:4` — `use std::future::Future;` is redundant: `Future` is in the Rust 2024 prelude (`edition = "2024"`). Dead import.
- `src/db/worker.rs:316-326` — the `else` branch of `connection.take()` is unreachable: the only caller reaches it right after `connection.as_mut()` returned `Some` (line 192). It duplicates the `QueryFailed("cancelled")` send below. Take the `Connection` by value in the caller (`connection.take()` at line 215, pass the owned struct) and the branch, the duplicated `CANCELLED.to_owned()` (lines 323, 343) and the dead path go away.
- `src/db/worker.rs:335` — `Ok(Err(_)) | Err(_) => None` spells out the catch-all; `timeout(..).await.ok().and_then(Result::ok).map(|(client, _)| Connection { .. })` or `_ => None` says the same. Taste; no rework on its own.




### test-coverage
# P-05 review — test-coverage, round 1

Scope: `git diff build...HEAD` (`src/db/worker.rs`, `tests/live.rs`). Live tests were not run by the implementer (implement-r1 l.55–56); unit suite green per verify log.

## Findings

- `tests/live.rs:737` (+ `cancel_and_collect` l.228) — **racy cancel test, will usually fail or pass for the wrong reason.** `send_query` is followed at once by `cancel.store(true)`; the worker wakes from `recv`, and its first act in `Execute` is `cancel.store(false)` (worker.rs, Execute arm). The test thread almost always stores `true` before the worker clears it, so the cancel is wiped and the 30 s `WAITFOR` runs past `CANCEL_WITHIN` → `collect` returns no `QueryFailed`. Fix: wait until the query is provably running (e.g. a short sleep / a `PRINT`-free probe, or cancel from a second thread after ~200 ms) before setting the flag. Until fixed, AC 4 (first-row wait, < 2 s, same DB after) has no reliable witness.

- `tests/live.rs` (missing) — **no test cancels a query while rows are actively streaming, and the code would fail it.** `wait_for` (worker.rs:460–469) only looks at the flag when one poll times out after 50 ms; `Ok(Ok(value))` returns without checking. A result set whose rows arrive faster than 50 ms apart (any large `SELECT`, e.g. `SELECT TOP 5000000 … FROM sys.all_objects a CROSS JOIN sys.all_objects b`) never times out, so the cancel is never seen until the query ends. AC 4 says "while a query streams **or** waits for its first row"; both live cancel tests only cover the waiting half (`a_cancel_keeps_the_rows_the_query_already_sent` cancels during the second batch's `WAITFOR`, not during streaming). Needed: a live test cancelling a long fast stream, asserting `QueryFailed("cancelled")` within `CANCEL_WITHIN`; it will expose the `wait_for` defect (check the flag on every `Ok` too).

- `src/db/worker.rs:349` — **AC 5 (failed reconnect → `QueryFailed("cancelled")` then `Disconnected`) has no test.** Implementer flags it as untestable live. It is testable without a server if the reconnect is reachable through a seam (e.g. `connect` behind the existing `spawn_with_connect_timeout`-style injection, or a live test whose kept config points at a login/DB that is dropped/disabled between connect and cancel). A swapped order or a missing `Disconnected` (UI keeps a dead connection, every query answers "not connected") ships unseen.

- `src/db/worker.rs:356` — **"`ContextChanged` if the key differs from before" after reconnect has no test, and its order relative to `QueryFailed` is not pinned.** The cancel test only checks the next `SELECT DB_NAME()`; a reconnect that lands elsewhere (USE fails because the DB went away) and silently skips `ContextChanged`, or sends it before `QueryFailed`, passes. Cheap live case: cancel while in a scratch DB that is set `OFFLINE`/dropped from a second connection before the cancel, assert `[failed, ContextChanged(<default>)]`.

- `src/db/worker.rs:737` `execute_clears_the_cancel_flag_before_it_starts` — catches only "no clear at all / clear only on the connected path". It does not show the behaviour the AC exists for: a stale flag does not cancel the next **real** query. Combined with the 50 ms poll, a live follow-up query (e.g. `database_of` after a cancel, where the flag is still `true`) passes even without the clear because it ends inside one poll. Add a live case: set flag, run `WAITFOR DELAY '00:00:00.3'; SELECT 1`, assert `QueryDone`.

## Covered adequately
- AC 1: `the_write_override_runs_one_script_on_a_read_only_connection_and_gates_the_next` (temp table survives → no backstop; next write refused).
- AC 2: `the_write_override_changes_nothing_on_a_normal_connection`.
- AC 6: `a_cancel_keeps_the_rows_the_query_already_sent` (sequence + chunk count), subject to the race fix above.



