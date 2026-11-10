# Review brief Q-09 — facet: architecture

You review ONE facet of card Q-09. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want to click a column header to sort and right-click to filter, so that I work with results the way other DB tools allow.

## Scope

- `src/ui/grid.rs`: `GridView`, `GridAction`, new `show_grid` signature
- `src/model/export.rs`: `order` parameter
- elsewhere only the compile fix the signature change forces (callers, struct literals, test helpers)

## Out of scope

- what the app does with an action (Q-24, Q-25)

## Acceptance criteria

- [ ] the grid draws row `i` of the screen from source row `order[i]` when `order` is Some; row numbers show the display position
- [ ] the sorted column's header shows SORT_ASCENDING / SORT_DESCENDING; a click on a header returns `GridAction::Sort(col)`
- [ ] with `filterable`, the header context menu offers `Filter on column` → `FilterColumn(col)`, the cell menu `Filter on this value` / `Exclude this value` → `FilterValue { col, row: <source row>, exclude }`; without it those entries are absent
- [ ] Ctrl+C on a cell or row copies the source row under the display row (tested with an order that is not the identity)
- [ ] `export(rs, rows, order, …)`: `rows` counts display rows; with an order the output follows it (tested for CSV)
- [ ] existing grid and export tests pass with `order: None` (same bugs caught)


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
