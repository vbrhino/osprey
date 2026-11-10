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

# P-05 review — code-guidelines (r1)

Scope: `git diff build...HEAD` (`src/db/worker.rs`, `tests/live.rs`). `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` green (276 unit passed, live ignored).

## Findings

- `src/db/worker.rs:543-559` — `execute` drops the `bool` of both final `send(..)` calls and returns `Ended::Reported` regardless; before this card that `false` ended the DB thread. Now a UI that dropped its receiver still gets a context query run against the server (`report_context`, line 213), and the "false means the UI dropped its receiver" contract every other path keeps is silently broken (the one other discarded `send`, line 99, is marked `// Deliberate:`). The two arms are also near-duplicates. Fix: build the event in the `match`, then `if send(events, notify, event) { Ended::Reported } else { Ended::Gone }`.
- `src/db/worker.rs:4` — `use std::future::Future;` is redundant: `Future` is in the Rust 2024 prelude (`edition = "2024"`). Dead import.
- `src/db/worker.rs:316-326` — the `else` branch of `connection.take()` is unreachable: the only caller reaches it right after `connection.as_mut()` returned `Some` (line 192). It duplicates the `QueryFailed("cancelled")` send below. Take the `Connection` by value in the caller (`connection.take()` at line 215, pass the owned struct) and the branch, the duplicated `CANCELLED.to_owned()` (lines 323, 343) and the dead path go away.
- `src/db/worker.rs:335` — `Ok(Err(_)) | Err(_) => None` spells out the catch-all; `timeout(..).await.ok().and_then(Result::ok).map(|(client, _)| Connection { .. })` or `_ => None` says the same. Taste; no rework on its own.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
