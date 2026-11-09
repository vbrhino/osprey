# Review brief M-04 — facet: architecture

You review ONE facet of card M-04. You do not fix anything; you do not commit.

## The card
## Story

As the DB thread, I want each SQL value formatted once, straight into the arena, the way SSMS shows it, so that the UI never formats and the hot path never allocates.

## Scope

- `src/model/cell.rs`: `write_cell` and tests

## Out of scope

- locale-specific formatting
- column type names (M-08)

## Acceptance criteria

- [ ] NULL of any variant returns false and writes nothing
- [ ] integers and floats print their `Display` form; `Bit` prints `1`/`0`
- [ ] `Numeric` prints its exact decimal (e.g. `123.4500` for scale 4)
- [ ] `Guid` prints uppercase hyphenated (`6F9619FF-8B86-D011-B42D-00C04FC964FF`)
- [ ] `Binary` prints `0x` + uppercase hex, at most the first 1024 bytes, then `…` if longer
- [ ] dates: datetime `2026-11-09 13:45:00.123`, datetime2 `2026-11-09 13:45:00.1234567` (fraction digits as stored, none if zero), smalldatetime `2026-11-09 13:45`, date `2026-11-09`, time `13:45:00.5`, datetimeoffset with `+01:00` offset
- [ ] `write_cell` appends to `out` (existing content kept) using `std::fmt::Write`, no intermediate `String`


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
