# Review brief Y-20 — facet: architecture

You review ONE facet of card Y-20. You do not fix anything; you do not commit.

## The card
## Story

As a user browsing a SQL Server, I want databases, schemas, tables, views, procedures and functions each marked with their own glyph and colour, so that the tree reads at a glance.

## Scope

- glyph + tone per node kind in `src/ui/explorer.rs` (map in architecture.md)
- `icons::FOLDER_SIMPLE`, `icons::TERMINAL`

## Out of scope

- Redis key tree and Elasticsearch index tree
- coloured names (only the glyph is coloured)
- column glyphs
- schema hide/favourite (Y-21)

## Acceptance criteria

- [ ] kittest: a database row, a schema row, the four branch headers and a table, view, procedure and function row each start with the glyph of the map in architecture.md, drawn in the colour of that map
- [ ] a starred table shows the star (accent) then the table glyph then the name
- [ ] the name text keeps the normal text colour; the current database stays bold
- [ ] row heights unchanged: the Y-16 virtualisation tests in conn_tree.rs and explorer.rs pass unedited
- [ ] `icons::ALL` holds FOLDER_SIMPLE and TERMINAL (count 43)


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
