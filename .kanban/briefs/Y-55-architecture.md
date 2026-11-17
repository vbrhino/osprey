# Review brief Y-55 — facet: architecture

You review ONE facet of card Y-55. You do not fix anything; you do not commit.

## The card
## Story

As a long-time user, I want the local store to stay small, so that recent objects and saved index views do not grow forever.

## Scope

- `recent_objects`: at most 500 rows per server; a touch past that deletes the oldest `last_used` rows of that server in the same transaction
- `index_views`: rows untouched for 180 days are pruned at startup next to `prune_history`

## Out of scope

- history (already bounded)

## Acceptance criteria

- [ ] store test: 600 touches on one server leave 500 rows, the newest; another server's rows are untouched
- [ ] store test: a view older than 180 days is gone after startup pruning, a fresh one stays
- [ ] a pruning failure is logged and does not stop startup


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
