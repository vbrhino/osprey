# Review brief F-11 — facet: test-coverage

You review ONE facet of card F-11. You do not fix anything; you do not commit.

## The card
## Story

As a developer, I want the assistant to read my plan, so that I get a likely cause and fix in plain words.

## Scope

- a button on the plan view builds a compact summary (operators, costs, warnings, missing indexes, skew; no row data; literals masked) and sends it through the existing AI path

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] a local-only profile never calls a remote provider (tested)
- [ ] the prompt is viewable before sending
- [ ] the summary stays under a fixed budget (tested); an estimated plan yields no actual-row claims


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
