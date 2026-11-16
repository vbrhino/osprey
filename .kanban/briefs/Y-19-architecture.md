# Review brief Y-19 — facet: architecture

You review ONE facet of card Y-19. You do not fix anything; you do not commit.

## The card
## Story

As a user with SQL Server, Redis and Elasticsearch profiles side by side, I want an icon per kind in front of each profile's name, so that I see at a glance what a profile connects to.

## Scope

- `icons::FILE_SQL`, `icons::STACK`, `icons::BINOCULARS` (in `ALL`)
- a kind glyph between the colour dot and the name of every profile row, hover = kind name

## Out of scope

- vendor logos
- icons in tabs, the profile form or the welcome page
- colours inside the trees (Y-20)

## Acceptance criteria

- [ ] kittest: a SQL Server, a Redis and an Elasticsearch profile each draw their own glyph (FILE_SQL, STACK, BINOCULARS) left of the name, right of the colour dot
- [ ] hovering the glyph shows `SQL Server` / `Redis` / `Elasticsearch` (`Kind::display`)
- [ ] the row height and the name label are unchanged: existing conn_tree tests stay green without edits to their row lookups
- [ ] `icons::ALL` holds the three new glyphs and the font test passes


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
