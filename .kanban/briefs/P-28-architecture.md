# Review brief P-28 — facet: architecture

You review ONE facet of card P-28. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want my AI provider commands saved, one of them the default, so that the AI panel knows what to run.

## Scope

- `src/store/ai.rs`: `AiProvider`, the three methods, tests

## Out of scope

- UI (P-29)

## Acceptance criteria

- [ ] `args` round-trip as a JSON array (spaces, quotes, unicode kept)
- [ ] saving one with `is_default: true` clears `is_default` on all others in the same transaction
- [ ] `ai_providers()` by name; delete removes one; a malformed `args` value loads as an error, not a panic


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
