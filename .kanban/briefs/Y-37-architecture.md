# Review brief Y-37 — facet: architecture

You review ONE facet of card Y-37. You do not fix anything; you do not commit.

## The card
## Story

As a user browsing a Redis key or an Elasticsearch index, I want the generated command folded to one line, so that the value gets the height and I still see what ran.

## Scope

- a tab whose source is `Key`, `Index` (and later `Topic`) draws a one-line strip instead of the editor: terminal glyph, the command or request line (first line, middle-elided), and `console` at the right
- clicking the strip (or `console`) unfolds the editor as today; the fold state is per tab and not stored
- typing in the unfolded editor turns the tab into a free console tab, as today; a free tab never folds
- SQL tabs (`Free`, `Table`) are unchanged

## Out of scope

- what the body below shows (later cards)
- history, AI, export

## Acceptance criteria

- [ ] kittest: opening `shop:customer:1` shows one strip `HGETALL shop:customer:1` (or its successor command) and no multiline editor; the grid starts directly below it
- [ ] kittest: clicking the strip shows the editor with the full text; typing a character turns the tab into a free tab whose editor stays open
- [ ] kittest: an index tab shows `GET /shop-orders-2026/_search` in the strip; the search bar and filters stay visible
- [ ] kittest: a table tab and a free SQL tab still show the editor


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
