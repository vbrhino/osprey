# Review brief F-22 — facet: code-guidelines

You review ONE facet of card F-22. You do not fix anything; you do not commit.

## The card
## Story

As a developer, I want to jump from a foreign key to its row and back, so that following data is a click.

## Scope

- table tab FK cell → `Go to referenced row` (parent table tab with filter chips); PK cell → `Referencing rows` per child table

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] a composite FK filters on all columns; a NULL FK shows no action (tested)
- [ ] the new tab shows its chips; works across schemas (live test)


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
