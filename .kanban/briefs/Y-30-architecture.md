# Review brief Y-30 — facet: architecture

You review ONE facet of card Y-30. You do not fix anything; you do not commit.

## The card
## Story

As a Belgian user, I want numbers with a decimal comma and dot thousands, dates as I read them and NULL drawn my way, so that results read naturally and paste into Excel as numbers.

## Scope

- `Preferences` ▸ `Grid` ▸ `Numbers`: `1,234.56` / `1.234,56` / `1234.56` (default); `Dates`: `2026-11-16` (default) / `16/11/2026`; `NULL`: `NULL` (default) / `∅` / empty
- the grid and the plain copy (Ctrl+C TSV) use them

## Out of scope

- CSV/JSON export, Copy as INSERT / IN-list / Markdown / JSON, the cell viewer's raw value: they keep the canonical SQL form
- time zones

## Acceptance criteria

- [ ] test: with `1.234,56`, a decimal `1234.5` shows `1.234,5`, a bigint `1234567` shows `1.234.567`, an int column holding a year `2026` shows `2.026` (all integer columns group), a varchar `1234.5` shows unchanged
- [ ] test: with `16/11/2026`, a date shows `16/11/2026`, a datetime2 `16/11/2026 14:03:07.1234567`; time-only and datetimeoffset keep their time and offset parts
- [ ] test: Copy as INSERT and the JSON export of the same rows produce exactly the text they produce with the defaults
- [ ] test: Ctrl+C TSV of a selection uses the chosen formats; NULL `empty` copies an empty field
- [ ] kittest: NULL `∅` draws `∅` in the weak colour; switching formats redraws open results without re-running the query
- [ ] perf: with the defaults the grid does no per-cell work beyond today's (formatting returns the borrowed text); the 1M-row grid bench stays within 5% (release)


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
