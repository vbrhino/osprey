# Review brief F-20 — facet: code-guidelines

You review ONE facet of card F-20. You do not fix anything; you do not commit.

## The card
## Story

As a developer, I want to find every proc, view or column that mentions a word, so that impact analysis is one search.

## Scope

- palette mode `Search everywhere`: names, column names and `sys.sql_modules.definition LIKE` across chosen databases; Enter opens the definition at the match

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] a string inside a proc body finds the proc (live test)
- [ ] results stream per database; cancel stops the rest
- [ ] each match shows database.schema.object and kind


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
