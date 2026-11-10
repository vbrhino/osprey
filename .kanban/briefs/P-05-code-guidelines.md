# Review brief P-05 — facet: code-guidelines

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

Judge only this card's commits: `git diff build...HEAD`, against `## Standards` above and the brief's
Standards section. Idiomatic Rust: borrow instead of clone, no needless `String` allocation on hot paths,
`match` over chains of `if let`, no dead code, no `#[allow(..)]` to silence clippy.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# P-05 review — code-guidelines (r2)

Scope: r1 findings against `git diff aea47fa..HEAD` (commit 2a6cea7). `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` green (276 unit passed, 29 live ignored).

## r1 findings

- `worker.rs` end of `execute` (now 549-561) — fixed: the event is built in one `match`, `send`'s result maps to `Ended::Reported` / `Ended::Gone`.
- `worker.rs:4` redundant `use std::future::Future` — fixed: removed.
- `reconnect_after_cancel` unreachable `else` — fixed: the caller now `take()`s the connection and passes it by value (`dropped: Connection`); the dead branch and the second `CANCELLED.to_owned()` are gone (one use left, line 346).
- `Ok(Err(_)) | Err(_)` — fixed: `.ok().and_then(Result::ok).map(..)`.

## New defects from the fix

None. Every `Execute` path that keeps the taken connection puts it back (refused by the gate, `Ended::Reported`); `Ended::Cancelled` hands it to the reconnect; `Ended::Gone` ends the thread, so leaving the slot empty is harmless.

VERDICT: accept

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
