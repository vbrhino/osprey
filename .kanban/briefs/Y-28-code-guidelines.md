# Review brief Y-28 — facet: code-guidelines

You review ONE facet of card Y-28. You do not fix anything; you do not commit.

## The card
## Story

As a user who finds a table with Ctrl+P, I want Alt+Enter to show it in the tree, so that I see where it lives and what sits next to it.

## Scope

- Alt+Enter in the palette opens database → schema in the tree (and lights the kind chip it needs), scrolls the row into view and highlights it for 2 s
- the palette draws kind glyphs and tones from the explorer's map (Y-20), not its own

## Out of scope

- arrow-key navigation inside the tree

## Acceptance criteria

- [ ] kittest: palette on `pay.PayRun`, Alt+Enter → the palette closes, database and `pay` are open, the `PayRun` row is on screen and highlighted; in filtered view the `Tables` chip of `pay` is lit
- [ ] test: palette rows for a table, view, procedure and function draw the same glyph and colour as the tree
- [ ] the palette's hint line names Alt+Enter


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`, against `## Standards` above and the brief's
Standards section. Idiomatic Rust: borrow instead of clone, no needless `String` allocation on hot paths,
`match` over chains of `if let`, no dead code, no `#[allow(..)]` to silence clippy.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
