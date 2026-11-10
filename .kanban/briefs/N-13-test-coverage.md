# Review brief N-13 — facet: test-coverage

You review ONE facet of card N-13. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want every query I run kept per database (not per connection), re-runs counted instead of duplicated, and favorites on top, so that I find my queries back on any profile that reaches that database.

## Scope

- `src/store/history.rs`: `HistoryEntry`, the four `Store` methods, tests

## Out of scope

- result data (never stored)
- UI (N-18)

## Acceptance criteria

- [ ] `record_query` stores the trimmed SQL; running the same text again on the same `DbKey` bumps `run_count` and `last_run`, keeps `first_run` and `favorite`
- [ ] the same SQL on another database or server is a separate entry
- [ ] blank SQL is not recorded
- [ ] `history` returns only that `DbKey`'s entries: favorites first, then newest `last_run`, at most `limit`
- [ ] `filter` is a case-insensitive substring; `%`, `_` and `\` in the filter match literally
- [ ] `set_history_favorite` and `delete_history` change only that entry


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
