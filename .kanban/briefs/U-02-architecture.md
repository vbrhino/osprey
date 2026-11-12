# Review brief U-02 — facet: architecture

You review ONE facet of card U-02. You do not fix anything; you do not commit.

## The card
## Story

As a user who starts the app small and then maximises it, I want the panels and columns to grow with the window, so that the extra space is used.

## Scope

- side panels keep their width as a fraction of the window (resizing by hand stores the new fraction)
- grid column widths: columns that were never resized by hand fill the extra width of the grid when the window grows

## Out of scope

- persisting layout across restarts (fine if it already happens)

## Acceptance criteria

- [ ] kittest: start at 900×600, resize to 1800×1000 → the left and right panels and the editor/grid area all grow (widths compared before/after)
- [ ] a panel resized by hand keeps its new fraction after a window resize (test)
- [ ] a grid opened at 900 px wide fills a 1800 px window after the resize, unless the user resized a column (test)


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
