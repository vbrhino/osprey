# Review brief F-15 — facet: code-guidelines

You review ONE facet of card F-15. You do not fix anything; you do not commit.

## The card
## Story

As a developer, I want logical reads and CPU per table after a run, so that tuning shows its effect.

## Scope

- editor toggle `IO/Time`: sends `SET STATISTICS IO, TIME ON` with the run; info messages parsed into a per-statement table with totals

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] a two-table join shows two rows plus totals (parser tested on English messages)
- [ ] raw messages stay available; non-English messages fall back to raw text
- [ ] toggle off sends no `SET`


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
