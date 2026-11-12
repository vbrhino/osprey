# Review brief A-07 — facet: architecture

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
