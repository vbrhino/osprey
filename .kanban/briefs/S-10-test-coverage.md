# Review brief S-10 — facet: test-coverage

You review ONE facet of card S-10. You do not fix anything; you do not commit.

## The card
## Story

As a user on Linux or WSL without a Secret Service, I want to connect anyway by typing the password, so that the app works there without storing secrets in a file.

## Scope

- `src/ui/app/connection.rs` + a small password dialog (new `src/ui/password_prompt.rs`)

## Out of scope

- any file-based secret store

## Acceptance criteria

- [ ] when reading the keychain fails, connect opens a modal `Password for <profile>` (masked, Enter = connect, Esc = cancel) with the note `Not stored: no keychain on this system`; the password is kept in memory for this run only and used for reconnects (tested with a failing fake keychain)
- [ ] saving a profile with a password while the keychain fails says `Password not stored: no keychain on this system` and saves the rest (tested)
- [ ] with a working keychain nothing changes (existing tests pass)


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
