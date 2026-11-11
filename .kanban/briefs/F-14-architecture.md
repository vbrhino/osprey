# Review brief F-14 — facet: architecture

You review ONE facet of card F-14. You do not fix anything; you do not commit.

## The card
## Story

As a developer, I want to filter rows of any result, so that I find the row I need in a big result.

## Scope

- Ctrl+F on a grid → filter box; non-matching rows hidden via a row index like the local sort, computed on a thread; `312 of 1 204 000`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] 1 000 000 rows filter in under 1 s release (perf scenario)
- [ ] clearing restores order and sort; copy and export follow the filter (tested)
- [ ] case-insensitive by default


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
