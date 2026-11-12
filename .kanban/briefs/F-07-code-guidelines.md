# Review brief F-07 — facet: code-guidelines

You review ONE facet of card F-07. You do not fix anything; you do not commit.

## The card
## Story

As a developer, I want the plan to show its missing-index hint with ready DDL, so that I know the index the optimiser asked for.

## Scope

- `src/model/plan.rs` parses `MissingIndexes/MissingIndexGroup` (`@Impact`, `ColumnGroup @Usage`)
- `src/ui/plan_view.rs`: banner with impact and copyable `CREATE INDEX`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] a plan with a hint shows banner and impact; one without shows none; several hints all listed
- [ ] the DDL lists equality, then inequality columns, then INCLUDE (tested on a fixture XML)
- [ ] copy only, never executes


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
