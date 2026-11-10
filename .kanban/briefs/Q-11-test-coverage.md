# Review brief Q-11 — facet: test-coverage

You review ONE facet of card Q-11. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want my table filters as chips above the grid that I can edit, remove and apply, so that filtering is quick and visible.

## Scope

- new `src/ui/filter_bar.rs`, `src/ui/mod.rs` declaration

## Out of scope

- the app wiring (Q-24)

## Acceptance criteria

- [ ] one chip per filter: column name, an operator combo (only the operators valid for its kind: Text Like/Equals/NotEquals/IsNull/IsNotNull; Number and Date Equals/NotEquals/AtLeast/AtMost/IsNull/IsNotNull; Bit and Other Equals/NotEquals/IsNull/IsNotNull), a value box (hidden for IsNull/IsNotNull), and an X button
- [ ] Enter in a value box or the Apply button returns `Apply`; X returns `Remove(i)`; Clear returns `Clear`
- [ ] `focus = Some(i)` gives chip `i`'s value box the keyboard focus that frame
- [ ] the operator list per kind is a pure function, tested; drawing is exempt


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
