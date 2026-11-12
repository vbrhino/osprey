# Review brief V-02 — facet: architecture

You review ONE facet of card V-02. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want to see that a result was paused and load more or all with one click, so that the limit never hides data from me.

## Scope

- setting `Row limit` (default 100 000, 0 = none) in settings and store
- each SQL run starts with allowance = limit; `Paused` shows the bar `Paused at N rows — Load N more · Load all · Stop`
- Load more raises the allowance by the limit; Stop cancels; Load all goes through V-03 (until then: lifts the allowance after a plain confirm)

## Out of scope

- the count (V-03)

## Acceptance criteria

- [ ] test with a fake handle: `Paused` shows the bar with the formatted count; Load more raises the allowance by the limit; Stop raises cancel and the status reads `stopped at N rows`
- [ ] limit 0 starts with no allowance (unlimited); the setting survives a restart (store test)
- [ ] the export dialog notes `exports the N loaded rows` while paused (test)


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
