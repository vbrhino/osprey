# Review brief Y-22 — facet: architecture

You review ONE facet of card Y-22. You do not fix anything; you do not commit.

## The card
## Story

As a user with tabs open on several clients and environments, I want the tab bar grouped as folder, then environment, then tabs, and the environment I work in shown unmistakably, so that I find my tab and never mistake production for test.

## Scope

- `Tabs::show_bar` draws three rows: folders, environments of the chosen folder, tabs of the chosen folder + environment
- an environment band: a full-width strip under the bar in the environment colour of the shown tab, with its label
- per (folder, environment) the last shown tab is remembered for the session

## Out of scope

- reordering tabs by drag
- saving the grouping or the remembered tab across restarts (tab order and binding are saved as now)
- changing the connection tree

## Acceptance criteria

- [ ] kittest: tabs bound to profiles in folders `A` (Test, Production) and `B` (Test) plus one unbound tab: row 1 shows `A`, `B`, `No connection`; with a tab of `A`/Production shown, row 2 shows `Test` and `Production` pills of folder A, and row 3 shows only the tabs of A/Production
- [ ] kittest: clicking folder `B` shows the last shown tab of B (else its first); clicking the `Test` pill of A shows the last shown tab of A/Test
- [ ] kittest: the shown tab's environment colours the band under the bar (`environment_color`), and the band names it (e.g. `PRODUCTION · <profile name>`); an unbound tab shows no band and no environment row
- [ ] each tab in row 3 starts with the kind glyph of its profile (Y-19 map), then the colour dot and title as now; close, rename, spinner and `+` work as before (existing tab tests pass unedited, or with only the row lookup adapted)
- [ ] a profile without a folder groups under `(no folder)`, the name the connection tree uses
- [ ] closing the last tab of an environment or folder removes that pill and shows the tab `Tabs::close` picks, as now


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
