# Review brief P-34 — facet: architecture

You review ONE facet of card P-34. You do not fix anything; you do not commit.

## The card
## Story

As an implementer of the app cards, I want `src/ui/app.rs` small enough to read in one go, so that a card that wires the app stays within its time box.

## Scope

- move `mod tests` (~2,400 of the 3,300 lines) out of `src/ui/app.rs` into `src/ui/app/tests/`, split by topic; `app.rs` keeps `#[cfg(test)] mod tests;`

## Out of scope

- the non-test code of `app.rs` (P-35); any change to a test

## Acceptance criteria

- [ ] `src/ui/app.rs` holds no test code; `src/ui/app/tests/mod.rs` holds the shared imports, constants, statics and helpers; topic files hold the tests
- [ ] the same tests pass, by name and count, as before the move
- [ ] no test body, helper or doc line changed (the diff is moves plus `mod`/`use`/visibility lines)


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
