# Review brief Y-51 — facet: architecture

You review ONE facet of card Y-51. You do not fix anything; you do not commit.

## The card
## Story

As a user with hundreds of saved connections, I want the left panel to cost nothing extra per frame, so that the window stays light.

## Scope

- the grouped/sorted profile list (`profiles::grouped` via `listed`) is built when the profiles or the filter change, cached on the tree, not per frame
- rows outside the panel viewport are not laid out (`show_rows`/fixed heights as the object tree does)

## Out of scope

- the object tree under a connection
- tab bar (Y-52)

## Acceptance criteria

- [ ] perf: idle frame with 1 000 profiles p95 ≤ 1 ms (today 3.85 ms)
- [ ] test: the list is rebuilt once after an edit and zero times over 10 idle frames (counter)
- [ ] kittest: a profile scrolled into view, the filter, folders and the Y-16 tests behave as before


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
