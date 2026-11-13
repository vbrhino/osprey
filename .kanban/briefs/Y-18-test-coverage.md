# Review brief Y-18 — facet: test-coverage

You review ONE facet of card Y-18. You do not fix anything; you do not commit.

## The card
## Story

As a user on a mis-mapped keyboard, I want no key chord to quit Osprey, so that I do not lose my work by accident.

## Scope

- egui quit_shortcuts emptied at startup

## Out of scope

- a confirm-on-close dialog

## Acceptance criteria

- [ ] kittest: COMMAND+Q (logical key Q) in the App sends no ViewportCommand::Close and the app keeps drawing
- [ ] test: the App's egui options have no quit shortcut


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
