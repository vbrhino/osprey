# Review brief Y-08 — facet: test-coverage

You review ONE facet of card Y-08. You do not fix anything; you do not commit.

## The card
## Story

As a user searching an index, I want to see where each hit matched, so that results I cannot explain make sense.

## Scope

- highlight in the search request
- highlight parsed per hit
- match column with the fragment
- matched cells accented

## Out of scope

- changing which documents match
- console tab
- SQL and Redis

## Acceptance criteria

- [ ] test: a search body with text carries the highlight block; without text it has none
- [ ] test: reply parsing keeps field and fragment per hit, markers mapped to ranges
- [ ] live ES: a document matching only in a field not shown by default gets a match column naming that field
- [ ] live ES: a term matching after the first line of a value is shown in the match fragment
- [ ] kittest: matched cells are drawn with the accent background; no markers appear in any cell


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
