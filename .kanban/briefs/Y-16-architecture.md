# Review brief Y-16 — facet: architecture

You review ONE facet of card Y-16. You do not fix anything; you do not commit.

## The card
## Story

As a user with many objects, indices or keys, I want the left panel to use its full height and show that more follows, so that nothing seems missing.

## Scope

- no nested vertical scroll areas in the left panel
- virtualised lists stay virtualised
- solid scroll bar and edge fade/hint

## Out of scope

- tree contents and actions

## Acceptance criteria

- [ ] kittest: an open SQL connection with 200 tables in a 800 px window shows rows down to the panel's bottom edge (last visible row bottom within one row height of the panel bottom)
- [ ] kittest: the same for 5,000 ES indices and 100,000 Redis keys; a frame with 100,000 keys draws in under 50 ms in a release-like test or stays virtualised (rows drawn < 200)
- [ ] kittest: with more rows than fit, a scroll bar is drawn without hovering and the bottom hint is present; scrolled to the end, the bottom hint is gone
- [ ] UAT render shows the index tree reaching the panel bottom (overseer checks the PNG)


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
