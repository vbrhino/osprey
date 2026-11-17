# Review brief Y-59 — facet: architecture

You review ONE facet of card Y-59. You do not fix anything; you do not commit.

## The card
## Story

As a user who scrolls a big result, I want memory to stay flat and frames smooth, so that scrolling a million rows does not leave 400 MiB and 65 ms hitches behind.

## Scope

- grid cells stop registering one focusable widget id per (row, col): cell interaction ids are derived from the cell's place on screen (visible row slot, column), or the body takes one click/drag response and hit-tests rows and columns itself; selection, drag-select, double-click, context menu and hover keep working
- the same check on the other virtualised lists (`explorer`, `key_tree`, `topic_tree`, `index_tree`): a row that scrolls out must not leave a focus id behind; fix those that do with the same pattern

## Out of scope

- patching or upgrading egui; the accesskit tree of the test harness

## Acceptance criteria

- [ ] perf: `PERF_ONLY=grid_forms_1m cargo run --release --example perf_load` — RSS growth < 32 MiB (the run reports it), p95 ≤ 4 ms, no frame over 16 ms; put the before/after numbers in the report
- [ ] test: after drawing 10 different screens of a 1 000 000-row grid, egui's focus-interested id count does not grow past the first screen's (measure through `ctx.memory(|m| ...)` or by counting distinct ids the grid hands to `interact`)
- [ ] the grid tests for click, shift-click, drag selection, double-click to the cell view, right-click menu and Ctrl+C pass unedited
- [ ] a tree of 10 000 rows scrolled to the end and back keeps a bounded id count (one test per list that needed the change)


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
