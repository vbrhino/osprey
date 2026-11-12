# Review brief A-08 — facet: architecture

You review ONE facet of card A-08. You do not fix anything; you do not commit.

## The card
## Story

As a user with dev and prod containers that share a server name, I want confirm-before-write per profile, so that switching it off on dev never switches it off on prod.

## Scope

- `db_settings` keyed by (profile_id, database) with migration; for Acceptance/Production the effective value is stored OR the environment default
- confirm is judged on the database each statement runs in (after `USE`)

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] test: two profiles with the same ServerName do not share the setting
- [ ] test: `USE other; DELETE …` uses `other`'s setting
- [ ] history and favourites may stay server-keyed (note it in the report)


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
