# Review brief T-01 — facet: architecture

You review ONE facet of card T-01. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want a long query in History to end in … before its labels, so that the text does not run into them.

## Scope

- `src/ui/history.rs` `show_row`: right-aligned labels first, the preview gets the rest with `.truncate()`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] a unit test with a 400-character query in a 300-pt panel shows the preview rect ending left of the run-count label
- [ ] hover text is the full query
- [ ] a UAT screenshot of a long history row shows no overlap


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
