# Review brief Y-26 — facet: test-coverage

You review ONE facet of card Y-26. You do not fix anything; you do not commit.

## The card
## Story

As a user scrolling through a long list of tables, I want the database and schema I am in pinned at the top of the panel, so that I keep my bearings.

## Scope

- a one-row bar at the top of the left panel's scroll area: `glyph database › glyph schema` of the first row on screen, when its headers scrolled out of view
- clicking a part scrolls to that header

## Out of scope

- breadcrumbs for Redis/ES trees
- a path for the profile/folder level

## Acceptance criteria

- [ ] kittest: a schema with 500 tables scrolled to row 200 shows `payroll › dbo` pinned at the top, in the Y-20 glyph colours; at the top of the list (headers visible) no bar is drawn
- [ ] kittest: clicking `dbo` in the bar scrolls so the `dbo` row is the first row on screen
- [ ] the bar is painted over the scroll area (no layout change): the Y-16 virtualisation and edge-hint tests pass unedited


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
