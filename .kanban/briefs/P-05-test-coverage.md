# Review brief P-05 — facet: test-coverage

You review ONE facet of card P-05. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want to run one script past the read-only gate when I explicitly allow it, and to cancel a query that runs too long, so that read-only stays the default without blocking me and a bad query never holds the app.

## Scope

- `src/db/worker.rs`: `allow_write`, cancel, tests
- `tests/live.rs`: live tests

## Out of scope

- UI (P-10)

## Acceptance criteria

- [ ] `Execute { allow_write: true }` on a read-only connection skips the gate and the backstop transaction for that command only; the next `Execute` without it is gated again (live: `SELECT 1 AS x INTO #t` succeeds with it, fails without it)
- [ ] `allow_write` on a connection that is not read-only changes nothing
- [ ] the cancel flag is cleared at the start of each `Execute`
- [ ] while a query streams or waits for its first row, a set flag is seen within ~100 ms: the stream and client are dropped, the worker reconnects with the kept config, re-runs `USE` of the database it was in, sends `QueryFailed { message: "cancelled" }`, then `ContextChanged` if the key differs from before (live: `WAITFOR DELAY '00:00:30'; SELECT 1` on a non-read-only connection is cancelled in < 2 s and a following `SELECT DB_NAME()` runs in the same database)
- [ ] a failed reconnect after cancel sends `QueryFailed("cancelled")` then `Disconnected`
- [ ] rows already sent before the cancel stay sent (the UI keeps them)


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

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

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
