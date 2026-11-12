# Review brief A-08 — facet: test-coverage

You review ONE facet of card A-08. You do not fix anything; you do not commit.

## The card
## Story

As a user with dev and prod containers that share a server name, I want confirm-before-write per profile, so that switching it off on dev never switches it off on prod.

## Scope

- `db_settings` keyed by (profile_id, database) with migration; for Acceptance/Production the effective value is stored OR the environment default
- confirm is judged on the database each statement runs in (after `USE`)

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] test: two profiles with the same ServerName do not share the setting
- [ ] test: `USE other; DELETE …` uses `other`'s setting
- [ ] history and favourites may stay server-keyed (note it in the report)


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
