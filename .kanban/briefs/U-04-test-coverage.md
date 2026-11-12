# Review brief U-04 — facet: test-coverage

You review ONE facet of card U-04. You do not fix anything; you do not commit.

## The card
## Story

As a user who folded a panel away, I want an obvious way back, so that I never hunt for a tiny caret.

## Scope

- the strip of a folded panel is ~28 px wide, full height, slightly lighter than the panel ground, with the panel's icon (PLUGS for connections, CLOCK_COUNTER_CLOCKWISE for History/AI) and the caret, hover highlight over the whole strip, and its name as vertical or tooltip text; a click anywhere on the strip unfolds

## Out of scope

- other layout

## Acceptance criteria

- [ ] the UAT screenshot `folded_panels_leave_a_strip_that_brings_them_back/02-both-folded.png` shows both strips with their icons clearly
- [ ] a click in the middle of a strip (not on the caret) unfolds the panel (kittest)
- [ ] the strips keep their accessible names `Show connections` / `Show history and AI`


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
