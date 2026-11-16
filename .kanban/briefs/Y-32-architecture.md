# Review brief Y-32 — facet: architecture

You review ONE facet of card Y-32. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want new Production profiles read-only unless I say otherwise, and the connections I had open to come back when I start Osprey, so that I am safe by default and back at work at once.

## Scope

- profile form: choosing `Production` for a NEW profile ticks `Read only` (the user can untick it); an existing profile is never changed
- `Preferences` ▸ `Reconnect at start` (default on): at exit the ids of open connections are saved; at start those whose password is stored (or need none) reconnect, the rest stay closed without a prompt

## Out of scope

- forcing read-only on Production
- reconnecting profiles whose password is not stored

## Acceptance criteria

- [ ] kittest: a new profile switched to `Production` shows `Read only` ticked; unticking it and saving keeps it off; editing an existing Production profile that is writable leaves it writable
- [ ] app test: with two connections open at exit, a new App on the same store reconnects both (one connect each) when their passwords are in the vault; a profile without a stored password is not connected and no password prompt opens
- [ ] app test: with `Reconnect at start` off, nothing connects at start
- [ ] app test: a reconnect that fails at start shows its error under the profile like a manual connect, and is not retried (Windows/NTLM lockout rule)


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
