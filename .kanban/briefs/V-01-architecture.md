# Review brief V-01 — facet: architecture

You review ONE facet of card V-01. You do not fix anything; you do not commit.

## The card
## Story

As a user who runs SELECT * on a huge table, I want the app to stop reading at 100 000 rows and wait, so that memory stays sane and I decide whether to load more.

## Scope

- `src/db/worker.rs`: a shared `allowance: Arc<AtomicU64>` on the handle; the read loop stops reading when rows reach it and waits (cancellable) until the allowance grows or cancel is raised
- `Event::Paused { query_id: u64, rows: u64 }` in `src/db/protocol.rs`; one ignore arm in the app until V-02

## Out of scope

- UI (V-02)
- count (V-03)

## Acceptance criteria

- [ ] live: with allowance 1000, a 50 000-row SELECT sends 1000 rows and `Paused { rows: 1000 }`, then nothing; raising the allowance to 2000 resumes and pauses at 2000; lifting it finishes with `QueryDone` and 50 000 rows in total
- [ ] live: cancel while paused ends the query with the rows kept (`QueryFailed`/cancel status as today) and the connection runs the next query
- [ ] rows already batched are flushed before `Paused`; the pause does not block the worker's other channels beyond this query


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. The card fills the file(s) `architecture.md`
assigns to it and implements the exact public signatures listed there; nothing else changes (no other
module, no `Cargo.toml`, no `lib.rs`/`mod.rs` beyond what the card names). Threading rules hold: the UI
never blocks, the DB thread owns the client, channels are `std::sync::mpsc`. Over-engineering (extra
abstractions, traits, generics nobody needs) is a finding as much as a gap.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
