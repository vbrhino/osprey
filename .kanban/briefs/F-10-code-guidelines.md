# Review brief F-10 — facet: code-guidelines

You review ONE facet of card F-10. You do not fix anything; you do not commit.

## The card
## Story

As a developer, I want two plans side by side with their differences, so that I see why a query changed.

## Scope

- pick two plans (tabs or files) → side by side, differing operators highlighted, a property table (cost, rows, memory grant, DOP, CE version)

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] identical plans report "no differences"; a seek versus a scan on the same table is highlighted (fixtures)
- [ ] a file compares with a live plan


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
