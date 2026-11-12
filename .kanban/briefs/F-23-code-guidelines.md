# Review brief F-23 — facet: code-guidelines

You review ONE facet of card F-23. You do not fix anything; you do not commit.

## The card
## Story

As a developer, I want to compare TST with ACC, so that I see which procs or columns differ before a release.

## Scope

- pick two connections/databases → objects only left, only right, different; click → text diff of definitions or column lists

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] a proc changed on one side is listed with a line diff; whitespace-only differences can be ignored (tested on fixtures)
- [ ] a column type change is shown
- [ ] 5 000 objects compare in under 5 s after fetch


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
