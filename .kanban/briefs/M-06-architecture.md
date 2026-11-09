# Review brief M-06 — facet: architecture

You review ONE facet of card M-06. You do not fix anything; you do not commit.

## The card
## Story

As the DB thread, I want to ship rows to the UI in chunks bounded by size and age, so that the first rows show up fast and a million rows do not flood the channel.

## Scope

- `src/db/protocol.rs`: `Command`, `Event`, `Batcher`, tests for `Batcher`

## Out of scope

- the thread itself (M-07)
- tests of the enums

## Acceptance criteria

- [ ] `row_done` returns `None` until `max_rows` complete rows, then `Some` chunk with exactly `max_rows` rows; the next chunk starts empty
- [ ] with `max_age` elapsed since the chunk's first row, `row_done` returns the chunk even if it holds 1 row
- [ ] the age clock starts at the first row of each new chunk, not at the previous flush
- [ ] `flush` returns the remaining rows, or `None` when the current chunk is empty
- [ ] each chunk carries the batcher's columns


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
