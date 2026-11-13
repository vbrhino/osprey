# Review brief Y-04 — facet: architecture

You review ONE facet of card Y-04. You do not fix anything; you do not commit.

## The card
## Story

As a user creating or editing a connection, I want to test it before saving, so that I know the details are right.

## Scope

- Test connection button in the profile form
- off-thread single connection test per engine
- result line with version and time or the error

## Out of scope

- changing how saved profiles connect
- credential store changes

## Acceptance criteria

- [ ] live SQL: Test connection with the test server's details shows 'Connected:' and the SQL Server version, nothing saved to the store
- [ ] live SQL: a wrong password shows the login error, the form stays open with its values
- [ ] live Redis and live ES: Test connection shows the server version
- [ ] kittest: editing a field after a result clears it; closing the form while a test runs does not crash or show a stale result later
- [ ] test: with an empty password field on a saved profile the stored password is used; with Auth::None no credential store call is made


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. The card fills the file(s) `architecture.md`
assigns to it and implements the exact public signatures listed there; nothing else changes (no other
module, no `Cargo.toml`, no `lib.rs`/`mod.rs` beyond what the card names). Threading rules hold: the UI
never blocks, the DB thread owns the client, channels are `std::sync::mpsc`. Over-engineering (extra
abstractions, traits, generics nobody needs) is a finding as much as a gap.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
