# Review brief Y-06 — facet: code-guidelines

You review ONE facet of card Y-06. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want to select one or more rows and copy them, so that I can paste results elsewhere.

## Scope

- #-cell click, Shift-click range, Ctrl-click toggle
- Ctrl+C copies rows (with header) or a block
- context menu Copy / Copy with header

## Out of scope

- export changes
- column selection

## Acceptance criteria

- [ ] kittest: click # of row 2, Shift-click # of row 4, Ctrl+C: clipboard holds header + rows 2-4 as TSV
- [ ] kittest: Ctrl-click # toggles a row in and out of the selection
- [ ] kittest: on a grid sorted descending, copying selected rows yields the rows as shown, not as stored
- [ ] kittest: a selected block of cells copies as TSV without header; one cell copies only its text
- [ ] kittest: with a text edit focused, Ctrl+C does not overwrite the clipboard with grid content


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
