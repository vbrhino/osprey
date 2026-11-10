# Review brief P-05 — facet: architecture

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

Judge only this card's commits: `git diff build...HEAD`. The card fills the file(s) `architecture.md`
assigns to it and implements the exact public signatures listed there; nothing else changes (no other
module, no `Cargo.toml`, no `lib.rs`/`mod.rs` beyond what the card names). Threading rules hold: the UI
never blocks, the DB thread owns the client, channels are `std::sync::mpsc`. Over-engineering (extra
abstractions, traits, generics nobody needs) is a finding as much as a gap.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# P-05 review — architecture (r1)

Scope check: `git diff build...HEAD` touches only `src/db/worker.rs` and `tests/live.rs` (plus the card move). No `Cargo.toml`, `lib.rs`, `mod.rs` or protocol change. `WorkerHandle { commands, events, cancel: Arc<AtomicBool> }` and `spawn` match architecture.md. The flag is the one allowed shared state; channels stay `std::sync::mpsc`; the client stays on the DB thread; the UI only stores the flag. Cancel follows the documented design: 50 ms `tokio::time::timeout` around the pending future (`wait_for`), drop stream and client, reconnect with the kept `ConnConfig`, `USE` the last known database, `QueryFailed("cancelled")`, then `ContextChanged` through `report_context`. A failed reconnect sends `Disconnected` and leaves `connection = None`. The open set is flushed before `Cancelled` propagates, so rows already sent stay sent. `fmt`, `clippy -D warnings` and `cargo test` are clean.

Findings (none blocking):

- src/db/worker.rs:544-559 — `execute` drops the `bool` that `send` returns and always returns `Ended::Reported`. When the UI has dropped its receiver, the worker still runs a context query before it sees the closed channel. Before this card it returned `false` at once. Fix: map a `false` from `send` to `Ended::Gone`. Matters only at shutdown; it keeps the "false = UI gone" contract that the other arms follow.
- .kanban/architecture.md:58 — "Cancel / timeouts are deferred (tiberius has no attention signal)" contradicts lines 45-50 and this card. It is out of this card's file scope, so the overseer should remove the line or narrow it to timeouts.
- Note: architecture.md:50 also clears the flag at the start of `Explain`. `Explain` is still a placeholder here (worker.rs:267), so that belongs to the plans card. Not a gap in P-05.

VERDICT: accept

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
