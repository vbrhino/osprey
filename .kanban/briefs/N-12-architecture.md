# Review brief N-12 — facet: architecture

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
