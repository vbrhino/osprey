# Review brief Y-13 — facet: code-guidelines

You review ONE facet of card Y-13. You do not fix anything; you do not commit.

## The card
## Story

As a user searching an index, I want the match column filled for keyword fields too, so that I see where every hit matched.

## Scope

- private-use highlight markers
- marks detection follows the constants
- stray marker chars in data stripped

## Out of scope

- match column layout
- which documents match

## Acceptance criteria

- [ ] live ES: searching a keyword field value (index with a keyword field `city` = `Gent`) gives a match cell `city: Gent` with `Gent` as the marked range
- [ ] live ES: searching a text field word gives a marked range around exactly that word
- [ ] test: a cell value containing U+E000 outside the match column shows without it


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
