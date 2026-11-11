# Review brief R-26 — facet: test-coverage

You review ONE facet of card R-26. You do not fix anything; you do not commit.

## The card
## Story

As a screen-reader user and as a UI test, I want the environment pill (`tst`, `prod`) announced, so that a production connection is not marked by colour alone.

## Scope

- `src/ui/theme.rs`: `pill`

## Out of scope

- visual change

## Acceptance criteria

- [ ] `pill(ui, text, color)` returns a response whose `WidgetInfo` is a `Label` named `environment <text>` (e.g. `environment prod`)
- [ ] a kittest test finds `environment prod` by label after drawing a pill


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
