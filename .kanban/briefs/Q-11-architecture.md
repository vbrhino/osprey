# Review brief Q-11 — facet: architecture

You review ONE facet of card Q-11. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want my table filters as chips above the grid that I can edit, remove and apply, so that filtering is quick and visible.

## Scope

- new `src/ui/filter_bar.rs`, `src/ui/mod.rs` declaration

## Out of scope

- the app wiring (Q-24)

## Acceptance criteria

- [ ] one chip per filter: column name, an operator combo (only the operators valid for its kind: Text Like/Equals/NotEquals/IsNull/IsNotNull; Number and Date Equals/NotEquals/AtLeast/AtMost/IsNull/IsNotNull; Bit and Other Equals/NotEquals/IsNull/IsNotNull), a value box (hidden for IsNull/IsNotNull), and an X button
- [ ] Enter in a value box or the Apply button returns `Apply`; X returns `Remove(i)`; Clear returns `Clear`
- [ ] `focus = Some(i)` gives chip `i`'s value box the keyboard focus that frame
- [ ] the operator list per kind is a pure function, tested; drawing is exempt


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
