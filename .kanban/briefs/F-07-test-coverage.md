# Review brief F-07 — facet: test-coverage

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

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
