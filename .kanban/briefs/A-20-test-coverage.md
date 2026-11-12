# Review brief A-20 — facet: test-coverage

You review ONE facet of card A-20. You do not fix anything; you do not commit.

## The card
## Story

As a Mac user, I want Cmd+Enter, Cmd+P, Cmd+T, Cmd+W, so that the app feels native.

## Scope

- `Modifiers::COMMAND` instead of `CTRL` for app shortcuts; Cmd/Ctrl+W closes a tab; `GO <n>` repeats the batch or is refused with a clear message; completion also opens on Alt+Space (Ctrl+Space is the macOS input-source switch)

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] kittest: Cmd+Enter runs, Cmd+W closes a tab (with COMMAND modifiers)
- [ ] test: `GO 3` runs the batch three times or gives the message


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
