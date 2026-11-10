# Review brief Q-06 — facet: test-coverage

You review ONE facet of card Q-06. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want a calm connection bar with a coloured environment pill, so that I see where I am without a flashing yellow band.

## Scope

- `src/ui/app/view.rs`: `show_connection` and its helpers

## Out of scope

- database selector per tab and tree (Q-17)

## Acceptance criteria

- [ ] the bar uses the normal panel fill; it shows `pill(environment label, profile_color)`, the profile name, the database, a `READ ONLY` chip with the LOCK icon on read-only profiles, the confirm-writes toggle, the server version in weak text, Disconnect and a GEAR settings button
- [ ] a production profile draws a 2 px line in its colour along the bottom of the bar; other environments do not
- [ ] the bar text helpers that tests use keep their results, or their tests are updated to the new text with the same bug each catches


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
