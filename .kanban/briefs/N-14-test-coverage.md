# Review brief N-14 — facet: test-coverage

You review ONE facet of card N-14. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want to star tables per database, so that the ones I use show up first in the explorer.

## Scope

- `src/store/favorites.rs`: `TableRef`, the two `Store` methods, tests

## Out of scope

- UI (N-16)

## Acceptance criteria

- [ ] `set_favorite_table(key, t, true)` twice keeps one row; `false` removes it; removing a missing one is Ok
- [ ] `favorite_tables(server)` groups by database, each list sorted by schema then name, and never returns another server's favorites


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
