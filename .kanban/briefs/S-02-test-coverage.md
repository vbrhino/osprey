# Review brief S-02 — facet: test-coverage

You review ONE facet of card S-02. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want one box to type words in before any chip, so that a plain search is one step.

## Scope

- `src/ui/filter_bar.rs`: `show_filter_bar(.., search: Option<&mut String>)`; its callers pass `None`

## Out of scope

- wiring for Elasticsearch (S-04)

## Acceptance criteria

- [ ] with `Some(text)` the bar starts with a text box (hint `Search all fields`, MAGNIFYING_GLASS icon) whose Enter returns `Apply`; with `None` nothing changes
- [ ] existing filter bar tests pass; a new test types in the box, presses Enter and gets `Apply` with the text set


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
