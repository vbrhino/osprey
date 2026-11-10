# Review brief N-14 — facet: architecture

You review ONE facet of card N-14. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want to star tables per database, so that the ones I use show up first in the explorer.

## Scope

- `src/store/favorites.rs`: `TableRef`, the two `Store` methods, tests

## Out of scope

- UI (N-16)

## Acceptance criteria

- [ ] `set_favorite_table(key, t, true)` twice keeps one row; `false` removes it; removing a missing one is Ok
- [ ] `favorite_tables(server)` groups by database, each list sorted by schema then name, and never returns another server's favorites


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
