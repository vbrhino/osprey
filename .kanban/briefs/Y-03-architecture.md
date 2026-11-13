# Review brief Y-03 — facet: architecture

You review ONE facet of card Y-03. You do not fix anything; you do not commit.

## The card
## Story

As a user whose password is not stored, I want Enter or a Connect button in the password prompt to connect, so that I can open the profile.

## Scope

- root cause of the lost Enter fixed
- Connect and Cancel buttons
- no key handler acts while a modal is open
- a wrong typed password is not kept for the session

## Out of scope

- the credential store (Y-02)
- profile form changes (Y-04)

## Acceptance criteria

- [ ] kittest: typing a password in the prompt and pressing Enter yields a connect with that password (through the App, not only the prompt type)
- [ ] kittest: clicking Connect does the same; Cancel and Esc close the prompt without connecting
- [ ] kittest: Enter while the prompt is open does not also trigger the tree or editor action it would trigger without the modal
- [ ] test: after an authentication failure the session password of that profile is gone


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
