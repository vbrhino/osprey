# Review brief F-05 — facet: test-coverage

You review ONE facet of card F-05. You do not fix anything; you do not commit.

## The card
## Story

As an Elasticsearch user, I want shards, unassigned reasons and index settings as tables, so that a yellow cluster explains itself.

## Scope

- `diagnostics/elasticsearch/{shards,allocation-explain,indices,nodes}.es`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] shards: `GET /_cat/shards?format=json` with state; allocation explain (`GET /_cluster/allocation/explain`, a 400 "no unassigned shards" becomes a one-row message); indices with settings (shards, replicas, refresh) and stats; nodes with heap and disk
- [ ] all pass the gate; live test on 19200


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
