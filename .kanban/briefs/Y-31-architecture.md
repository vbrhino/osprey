# Review brief Y-31 — facet: architecture

You review ONE facet of card Y-31. You do not fix anything; you do not commit.

## The card
## Story

As a user writing SQL all day, I want to set the editor's font size, line numbers, line wrapping and tab width, so that the editor fits how I work.

## Scope

- `Preferences` ▸ `Editor`: `Font size` Small/Normal/Big (independent of Text size), `Line numbers`, `Wrap lines`, `Tab width` 2/4/8

## Out of scope

- fonts other than the bundled monospace
- per-tab settings

## Acceptance criteria

- [ ] kittest: line numbers on draws a gutter with 1..n aligned to the lines, also when lines wrap (number only on the first visual row); off draws none
- [ ] kittest: wrap off makes a long line scroll horizontally; on wraps it at the editor width
- [ ] test: Tab with width 2 inserts two spaces (and snippet Tab still expands a snippet first)
- [ ] test: Big makes the editor font larger without changing the grid or tree text
- [ ] settings round-trip and survive a restart; syntax colouring and bracket matching still work (existing editor tests pass)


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
