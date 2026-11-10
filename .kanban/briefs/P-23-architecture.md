# Review brief P-23 — facet: architecture

You review ONE facet of card P-23. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want several editor tabs, each keeping its own results, and to pin a result set so the next run does not replace it, so that I compare and switch without re-running.

## Scope

- `src/ui/tabs.rs`: `Tab`, `Tabs`, tests

## Out of scope

- wiring (P-24)

## Acceptance criteria

- [ ] `new(saved)` restores titles and SQL, at least one tab (`Query 1`)
- [ ] `add` appends `Query N` (lowest free N) and selects it; `close` of the last tab leaves one empty tab; closing the running tab keeps `running` pointing at nothing (its results are dropped)
- [ ] `start(query_id)` marks the active tab running and clears its sets and plans (not its pinned sets); `running(id)` returns that tab only for the current id; `finish` clears `running`
- [ ] `pin(i)` copies set `i` of the active tab into `pinned` titled `Result i — HH:MM`; pinned sets survive later runs
- [ ] `saved()` returns title + editor text per tab in order
- [ ] the tab strip: click selects, `×` closes, `+` adds, double-click renames inline; the running tab shows a spinner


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
