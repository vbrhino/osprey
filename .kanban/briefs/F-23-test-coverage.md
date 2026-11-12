# Review brief F-23 — facet: test-coverage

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
