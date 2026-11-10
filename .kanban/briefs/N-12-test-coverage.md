# Review brief N-12 — facet: test-coverage

You review ONE facet of card N-12. You do not fix anything; you do not commit.

## The card
## Story

As a user with client credentials, I want passwords kept in the macOS Keychain (Secret Service on Linux), so that they are encrypted by the OS and never sit in a file the app writes.

## Scope

- `src/store/secrets.rs`: `SecretError`, `set_password`, `password`, `delete_password`, one ignored round-trip test

## Out of scope

- any file storage of secrets
- a master password

## Acceptance criteria

- [ ] service `mssql-ui`, account `profile-<id>`
- [ ] `password` of a missing entry is `Ok(None)` (keyring `NoEntry`), not an error
- [ ] `delete_password` of a missing entry is `Ok(())`
- [ ] every other keyring error becomes `SecretError` with its text
- [ ] an `#[ignore]` test round-trips set → get → delete → get `None` on a throwaway id (the overseer runs it; it may prompt for Keychain access)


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
