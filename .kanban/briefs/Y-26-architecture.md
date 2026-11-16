# Review brief Y-26 — facet: architecture

You review ONE facet of card Y-26. You do not fix anything; you do not commit.

## The card
## Story

As a user scrolling through a long list of tables, I want the database and schema I am in pinned at the top of the panel, so that I keep my bearings.

## Scope

- a one-row bar at the top of the left panel's scroll area: `glyph database › glyph schema` of the first row on screen, when its headers scrolled out of view
- clicking a part scrolls to that header

## Out of scope

- breadcrumbs for Redis/ES trees
- a path for the profile/folder level

## Acceptance criteria

- [ ] kittest: a schema with 500 tables scrolled to row 200 shows `payroll › dbo` pinned at the top, in the Y-20 glyph colours; at the top of the list (headers visible) no bar is drawn
- [ ] kittest: clicking `dbo` in the bar scrolls so the `dbo` row is the first row on screen
- [ ] the bar is painted over the scroll area (no layout change): the Y-16 virtualisation and edge-hint tests pass unedited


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
