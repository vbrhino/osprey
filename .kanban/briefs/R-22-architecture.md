# Review brief R-22 — facet: architecture

You review ONE facet of card R-22. You do not fix anything; you do not commit.

## The card
## Story

As a user of databases with thousands of tables, I want the object tree to stay smooth, so that a schema with 10 000 tables does not slow down every frame.

## Scope

- `src/ui/explorer.rs`

## Out of scope

- other trees

## Acceptance criteria

- [ ] `show` no longer clones nodes or removes and re-inserts map entries per frame (borrow instead; `src/ui/explorer.rs` ~224-231)
- [ ] a long object list under one node is drawn with `ScrollArea::show_rows` (or an equivalent that lays out only visible rows)
- [ ] all existing explorer tests pass unchanged
- [ ] `explorer_10k` p95 ≤ 4 ms (baseline 20,5 ms); report before/after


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
