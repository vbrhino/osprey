# Review brief U-01 — facet: test-coverage

You review ONE facet of card U-01. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want every filter chip visible, a missing full backup flagged and the health pill readable, so that the new views work at a glance.

## Scope

- `src/ui/filter_bar.rs`: chips wrap to the next line (`ui.horizontal_wrapped`)
- `src/db/health.rs`: `Last full backup never` or older than 7 days → warn
- `src/ui/health_widget.rs`: pill text at the body size of the bar

## Out of scope

- anything else

## Acceptance criteria

- [ ] a filter bar with four chips in a 600-pt panel shows all four (kittest: each chip's value box is found)
- [ ] `assess` with no full backup → warn (table test)
- [ ] the pill text uses the same font size as the bar's other labels (test on the galley size)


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
