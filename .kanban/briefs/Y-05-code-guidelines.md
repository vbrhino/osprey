# Review brief Y-05 — facet: code-guidelines

You review ONE facet of card Y-05. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want to read the full column headers, so that the grid looks right.

## Scope

- header height derived from text height plus button padding
- same cause fixed in the trees if present

## Out of scope

- body row height
- header styling

## Acceptance criteria

- [ ] kittest: the header label rect of a column lies inside its header cell rect (fails on the old height)
- [ ] kittest: clicking a header still sorts and right-click still offers the filter menu
- [ ] UAT render of a grid shows full-height headers (overseer checks the PNG)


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
