# Review brief M-09 — facet: architecture

You review ONE facet of card M-09. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want to scroll a million-row result smoothly, so that big results are as usable as small ones.

## Scope

- `src/ui/grid.rs`: `column_widths`, `show_grid`, tests for `column_widths`

## Out of scope

- sorting, filtering, selection, copy
- computing widths per frame (the caller caches them)

## Acceptance criteria

- [ ] `column_widths` uses the larger of header and cell length in chars (not bytes: `é` counts 1)
- [ ] a NULL cell counts as 4 chars (`NULL`)
- [ ] only the first `sample_rows` rows are measured
- [ ] each width is `chars * char_width` clamped to `[min, max]`
- [ ] `show_grid` renders a row-number column plus one column per result column with `TableBuilder ... body(|b| b.rows(..))`, so only visible rows are laid out (checked by the overseer at 1 M rows)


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
