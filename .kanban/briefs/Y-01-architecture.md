# Review brief Y-01 — facet: architecture

You review ONE facet of card Y-01. You do not fix anything; you do not commit.

## The card
## Story

As a user of an Elasticsearch or Redis without authentication, I want to save and open that profile without any password or keychain, so that it connects on every system.

## Scope

- `Auth` on profiles, store migration 7
- Authentication choice in the profile form for ES and Redis
- `Auth::None` skips the credential store on connect and on save

## Out of scope

- the credential store itself (Y-02)
- SQL Server auth modes

## Acceptance criteria

- [ ] test: an ES profile with `Auth::None` connects without calling `keychain.password` and without a prompt, also when the keychain fn returns an error
- [ ] test: migration 7 leaves existing profiles on `Auth::Password`
- [ ] kittest: choosing None in the ES form hides User and Password and saves `Auth::None`
- [ ] live ES: a profile with `Auth::None` against a server without security returns `_cat/indices` (use a test that starts from the existing live_es helpers; if the test ES requires auth, assert the 401 is shown as an auth error, not a keychain error)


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
