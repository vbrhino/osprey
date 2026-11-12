# Review brief V-02 — facet: test-coverage

You review ONE facet of card V-02. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want to see that a result was paused and load more or all with one click, so that the limit never hides data from me.

## Scope

- setting `Row limit` (default 100 000, 0 = none) in settings and store
- each SQL run starts with allowance = limit; `Paused` shows the bar `Paused at N rows — Load N more · Load all · Stop`
- Load more raises the allowance by the limit; Stop cancels; Load all goes through V-03 (until then: lifts the allowance after a plain confirm)

## Out of scope

- the count (V-03)

## Acceptance criteria

- [ ] test with a fake handle: `Paused` shows the bar with the formatted count; Load more raises the allowance by the limit; Stop raises cancel and the status reads `stopped at N rows`
- [ ] limit 0 starts with no allowance (unlimited); the setting survives a restart (store test)
- [ ] the export dialog notes `exports the N loaded rows` while paused (test)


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
