# Review brief Y-45 — facet: architecture

You review ONE facet of card Y-45. You do not fix anything; you do not commit.

## The card
## Story

As a user browsing an index, I want the selected hit shown as a whole document beside the grid, with nested arrays as small tables, so that I read an order without scrolling sideways.

## Scope

- right of the hits grid, the pane of Y-40 (same fold and width): title `_id`; the top-level fields as a key/value list in mapping order; a nested array as a subtable (columns = its object keys); an object as a collapsible group; scalars through `value_view`
- the pane follows the selected row; arrow keys move it
- `Copy as JSON` copies the `_source`

## Out of scope

- Discover-style field list (S:A not chosen)
- histogram, top values

## Acceptance criteria

- [ ] kittest: selecting the first hit of a seeded result shows `created`, `customer_id`, `status`, `total` and a `lines` subtable with columns `sku qty`
- [ ] kittest: Down moves the pane to the next hit
- [ ] test: `Copy as JSON` gives exactly the `_source` object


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
