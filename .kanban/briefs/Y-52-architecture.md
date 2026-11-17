# Review brief Y-52 — facet: architecture

You review ONE facet of card Y-52. You do not fix anything; you do not commit.

## The card
## Story

As a user with many tabs and connections, I want the tab bar to cost a lookup per tab, not a scan and two string copies, so that frames stay flat.

## Scope

- `TabOwner` borrows from the profile (`&str`), no `String` clone per tab per frame
- profiles found by id through a map rebuilt when the profiles change, not `iter().find` per tab
- the folder list of the bar is computed when tabs or profiles change, not sorted per frame

## Out of scope

- tab bar look (Y-22 stays)

## Acceptance criteria

- [ ] perf: 50 tabs and 1 000 profiles, frame p95 ≤ 1 ms
- [ ] the Y-22 tab bar tests pass unedited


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
