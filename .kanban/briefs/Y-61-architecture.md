# Review brief Y-61 — facet: architecture

You review ONE facet of card Y-61. You do not fix anything; you do not commit.

## The card
## Story

As a user of a database with thousands of tables, I want to click in the tree and type `paa5` to land on `GBVPAA51`, highlighted, so that I find a table without scrolling or a filter box.

## Scope

- tree-active flag on the left panel (set by a click in it, cleared by a click outside), keys taken only while no TextEdit has focus
- `SpeedSearch { query, hits, at }`: hits from the scope link's loaded `Contents`, current database first, ranked by `palette::rank` with a final tiebreak on name
- the current hit revealed with `Explorer::reveal`, the matched span on `bracket_fill`; next / previous / Esc / Backspace as in the architecture
- overlay at the bottom of the panel: `query  n / m`, or the no-match line; a hint `type to find` in the tooltip of the object filter box

## Out of scope

- Redis, Elasticsearch, Pulsar trees
- fuzzy (subsequence) matching
- merging the connection filter or removing per-link boxes
- loading unexpanded databases

## Acceptance criteria

- [ ] kittest: with `GBVPAA01`, `GBVPAA51`, `GBVPAA52` loaded, a click in the tree then typing `paa5` reveals and lights `GBVPAA51`, and its label highlights `PAA5`
- [ ] kittest: Enter moves to `GBVPAA52`, Enter again wraps to `GBVPAA51`; Shift+Enter goes back; the overlay shows `1 / 2`
- [ ] kittest: `dbo.paa` matches by `schema.name`; a hit in the current database comes before an equal hit in another loaded database
- [ ] kittest: with the editor focused, typing does not start a search; after a click in the grid, typing does not either
- [ ] kittest: Esc ends the search and the overlay; a query without hits shows the no-match line and lights nothing
- [ ] perf: typing a character with 10 000 loaded objects costs one ranking (counter), not one per frame; frame p95 within the tree budget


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
