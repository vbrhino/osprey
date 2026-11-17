# Review brief Y-42 — facet: test-coverage

You review ONE facet of card Y-42. You do not fix anything; you do not commit.

## The card
## Story

As a user opening a Redis stream, I want its entries newest first with the fields as columns, and its consumer groups with their pending count, so that I see whether readers keep up.

## Scope

- entries via `XREVRANGE` paged (Y-38), columns: time (from the id's ms, local), id (weak), then the union of field names in first-seen order
- under the grid a groups row from `XINFO GROUPS`: name, pending, consumers, lag (Redis ≥ 7); a group with pending > 0 is drawn as a warning pill
- click a group: `XINFO CONSUMERS k g` in the value pane (name, pending, idle)

## Out of scope

- `XREADGROUP`, acking, claiming (writes)

## Acceptance criteria

- [ ] live: a stream with 3 entries (fields `type`, `order`) and a group `billing` with 1 pending shows the entries newest first, columns `time id type order`, and `billing · 1 pending`
- [ ] test: an entry missing a field leaves its cell empty, not shifted
- [ ] test: only `XREVRANGE`, `XINFO GROUPS`, `XINFO CONSUMERS` are sent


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
