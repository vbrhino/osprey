# Review brief Q-16 — facet: architecture

You review ONE facet of card Q-16. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want my saved connections as the root of the side tree, with each open connection's databases below it, like IntelliJ's Database panel.

## Scope

- new `src/ui/conn_tree.rs`, `src/ui/mod.rs` declaration

## Out of scope

- using it in the app (Q-17)
- Redis key tree (Q-22)

## Acceptance criteria

- [ ] folders (collapsible) → profiles: colour dot (`profile_color`), name, environment pill, LOCK icon when read-only, PLUGS_CONNECTED when open
- [ ] expanding a closed profile returns `Connect(id)`; an open profile shows `link.explorer.show(..)` below it and wraps each `ExplorerAction` in `TreeAction::Explorer { profile_id, action }`
- [ ] profile context menu: New query, Connect/Disconnect, Edit, Duplicate, Delete; folder menu: New connection here; the panel has a filter box (matches profile names) and a `New connection` button
- [ ] double-click on a profile returns `NewQuery(id)` (connecting first is the app's job)
- [ ] the grouping (folders sorted, profiles by environment then name, filter) is a pure fn, tested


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
