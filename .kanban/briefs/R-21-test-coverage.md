# Review brief R-21 — facet: test-coverage

You review ONE facet of card R-21. You do not fix anything; you do not commit.

## The card
## Story

As a user with a big keyspace, I want the key tree to stay smooth, so that 10 000 keys do not slow down every frame.

## Scope

- `src/ui/key_tree.rs`

## Out of scope

- other trees

## Acceptance criteria

- [ ] `children(..)` is computed when a scan answer is applied (or a filter changes), cached per prefix, not every frame
- [ ] a long list of rows under one node is drawn with `ScrollArea::show_rows` (or an equivalent that lays out only visible rows)
- [ ] all existing key tree tests pass unchanged; a new test proves the cache is refreshed when a new scan answer for the same prefix arrives
- [ ] `key_tree_10k` p95 ≤ 4 ms (baseline 19,6 ms); report before/after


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
