# Review brief Y-54 — facet: test-coverage

You review ONE facet of card Y-54. You do not fix anything; you do not commit.

## The card
## Story

As a user who browses large ES results, I want closing a tab to free its rows, so that memory does not keep a set nobody shows.

## Scope

- `doc_view::Held` keeps the `Document`, the row and a cheap identity of the set (pointer + generation or the query id), not an `Arc<ResultSet>`
- the same check for `value_view`'s cache if it holds a set

## Out of scope

- the look of the pane

## Acceptance criteria

- [ ] test: after the tab with a 100 000-row set closes, the set's `Arc::strong_count` drops to zero (a `Weak` kept by the test upgrades to None)
- [ ] test: the document of a row is still read once over 10 frames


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
