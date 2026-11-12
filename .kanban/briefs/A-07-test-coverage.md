# Review brief A-07 — facet: test-coverage

You review ONE facet of card A-07. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want a new profile never to inherit an old profile's password, so that a secret is never sent to the wrong host.

## Scope

- profiles get a random UUID (store migration) used as keychain account `profile-<uuid>`; existing entries migrate on first read
- creating a profile without a password deletes any entry under its account

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] test: delete profile 3, create a new one (gets id 3) without password → connect uses an empty password
- [ ] test: migration keeps an existing profile's password reachable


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
