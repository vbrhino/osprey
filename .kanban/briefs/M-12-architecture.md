# Review brief M-12 — facet: architecture

You review ONE facet of card M-12. You do not fix anything; you do not commit.

## The card
## Story

As the app, I want all event handling in a pure reducer, so that the UI logic is tested without a window and stale events of an earlier query can never corrupt the current results.

## Scope

- `src/ui/session.rs`: `Status`, `Session`, tests

## Out of scope

- egui code
- column widths (the app caches those)

## Acceptance criteria

- [ ] `start_query` increments `query_id`, clears `sets`, sets `Running { rows: 0 }` and returns the new id
- [ ] events whose `query_id` is not the current one change nothing
- [ ] `ResultStarted` creates the set at `set_index`; `Rows` appends to that set and adds to `Running.rows`
- [ ] `QueryDone` → `Done { rows, elapsed }`; `QueryFailed` → `Failed(message)` and keeps the rows already received
- [ ] `Connected` sets `server` and clears `connect_error`; `ConnectFailed` sets `connect_error`; `Disconnected` clears `server` and, if a query was running, sets `Failed("disconnected")`
- [ ] an `append` `CapacityError` sets `Failed("result too large")`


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

# Review M-12 — architecture — r1

Scope check: `git diff build...HEAD` touches only `src/ui/session.rs`. `Status`, `Session` and the `start_query` / `is_running` / `apply` signatures match `architecture.md`. No egui, no I/O, no new traits or generics. `cargo fmt --check`, `clippy -D warnings` and `cargo test` are clean (7 session tests pass, 1 ignored).

## Findings

- `src/ui/session.rs:85-99` (`QueryDone` / `QueryFailed` arms) and `:120-131` (`add_rows`): the only guard is `query_id == self.query_id`. Once the current query reaches `Failed`, nothing stops its own later events. The worker does not know the UI rejected a chunk, so it keeps streaming and then sends `QueryDone`, which overwrites `Failed("result too large")` with `Done { rows: total_rows }`. A later, smaller `Rows` chunk can still `append`, so the set gets a hole in the middle with no visible error.
  - Why it matters: the acceptance criterion "CapacityError sets Failed" holds only until the next event. In the real flow the user sees `Done` over a silently truncated grid, which is the corruption this story exists to prevent.
  - Fix: treat `Failed` as terminal for the current query. Ignore `ResultStarted`, `Rows`, `QueryDone` and `QueryFailed` unless `query_id == self.query_id && self.is_running()`. Add a test: capacity failure, then `QueryDone`, and `Failed` stays. The test needs a seam smaller than 4 GiB, or put the assertion in the existing ignored test.
- `src/ui/session.rs:117-125` (`add_rows`, the `set.columns().is_empty()` branch): `Rows` without a prior `ResultStarted` silently takes the chunk's columns. The protocol always sends `ResultStarted` first, so this branch handles a case that cannot happen and would hide a worker bug. Minor and not blocking: drop it and rely on `append`'s `debug_assert`, or keep it and say in the doc comment that it is defensive.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
