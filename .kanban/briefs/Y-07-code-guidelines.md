# Review brief Y-07 — facet: code-guidelines

You review ONE facet of card Y-07. You do not fix anything; you do not commit.

## The card
## Story

As a user with long ES index names, I want to see the part that differs, so that I can tell indices apart.

## Scope

- elide_middle helper
- used in index tree names and grid cells
- hover shows the full text
- double-click the header edge fits the column

## Out of scope

- grouping indices by prefix

## Acceptance criteria

- [ ] test: elide_middle keeps the text when it fits, else head…tail within the width with tail >= head, never splits a char (multibyte input)
- [ ] test: elide_middle with a width below the ellipsis returns just the ellipsis
- [ ] kittest: two index names that share 35 characters show different text in a 200 px wide tree
- [ ] kittest: double-clicking the header edge widens a column to fit its longest sampled value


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
