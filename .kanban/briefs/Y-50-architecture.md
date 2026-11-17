# Review brief Y-50 — facet: architecture

You review ONE facet of card Y-50. You do not fix anything; you do not commit.

## The card
## Story

As a user who picks a number format and scrolls a big result, I want the grid to keep memory flat and frames smooth, so that a million rows do not cost half a gigabyte.

## Scope

- `ui::grid::Forms` keeps forms for at most ~4 screens of visible cells; forms of rows that left that window are dropped as the scroll moves
- the per-cell build-once behaviour stays (a cell on screen is built once, not per frame)

## Out of scope

- other caches (Y-54)

## Acceptance criteria

- [ ] perf: `grid_forms_1m` (1 000 000 × 8 int, `Comma`) grows RSS by < 8 MiB; frame p95 ≤ 4 ms, no frame over 16 ms
- [ ] test: the existing `Forms::built` counter still shows one build per visible cell over 10 frames
- [ ] test: after scrolling past 10 screens the cache holds at most 4 screens of entries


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
