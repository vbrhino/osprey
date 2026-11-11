# Review brief R-24 — facet: test-coverage

You review ONE facet of card R-24. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want `GET /_all/_search` and `GET /_all/_mapping` to work on a read-only connection, so that searching every index is possible.

## Scope

- `src/es/readonly.rs`

## Out of scope

- any other endpoint

## Acceptance criteria

- [ ] a leading `_all` segment counts as an index name: `GET /_all/_search`, `POST /_all/_count`, `GET /_all/_mapping` pass; `POST /_all/_bulk`, `POST /_all/_update_by_query` and `DELETE /_all` stay refused (table tests)
- [ ] `GET /_all` (index info) passes; `POST /_all` refused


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
