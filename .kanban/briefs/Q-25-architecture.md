# Review brief Q-25 — facet: architecture

You review ONE facet of card Q-25. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want to sort the rows of any query by clicking a header, without the window freezing on big results.

## Scope

- `src/ui/app/*.rs`: `Sort` on free query tabs, sort thread, display order for copy, cell viewer and export

## Out of scope

- table tabs (Q-24)

## Acceptance criteria

- [ ] `Sort(col)` on a free query tab cycles asc → desc → off on that tab's `order`; the permutation comes from `model::sort::sort_order` on a short-lived thread with a clone of the set, delivered over a channel like exports (tested with a fake: the result lands on the tab that asked, a stale result for another set or tab is dropped)
- [ ] while the tab's query runs, `Sort` is ignored
- [ ] the grid, the cell viewer, row copy and export of that set use the permutation (tested for the cell viewer and export)
- [ ] running the tab again clears its order


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. The card fills the file(s) `architecture.md`
assigns to it and implements the exact public signatures listed there; nothing else changes (no other
module, no `Cargo.toml`, no `lib.rs`/`mod.rs` beyond what the card names). Threading rules hold: the UI
never blocks, the DB thread owns the client, channels are `std::sync::mpsc`. Over-engineering (extra
abstractions, traits, generics nobody needs) is a finding as much as a gap.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# Q-25 review — architecture (r1)

Checked: `git diff build...HEAD`; fmt, clippy -D warnings and tests pass (743 passed). Files touched stay inside `src/ui/app/*`; no new traits/generics; `std::sync::mpsc` and a short-lived thread like export; UI never blocks.

## Findings

- src/ui/app/view.rs:~468 (`order: order_of(tab)`), src/ui/app/export.rs (`copy_set`, `write_export`, `show_cell_viewer`) — the permutation is per tab (`Tab.order`) but is applied to every result slot (`Set(n)`, `Pinned(n)`), while `Asking.slot` is only used to drop stale answers. Sort `Set(0)`, then switch to `Set(1)` or a pinned set: the grid, cell viewer, copy and export of that other set are drawn through set 0's permutation (wrong rows; indices beyond a shorter set's row count; the header arrow is shown on a set that was never sorted). Violates "display order is what the user sees and gets". Fix: store which slot the order belongs to (e.g. in the order tuple or a sibling field on Tab/App) and have `order_of` return it only for that slot, or clear/ignore it when `self.tab` differs from the sorted slot. Add a test: sorted set 0, view set 1, assert natural order in grid, viewer and export.
- src/ui/app/sort.rs:70 (`sort_request`) — click on a slot whose column is not the sorted one, or on another slot than the sorted one, cycles from the other slot's order (`tab.order` consulted regardless of slot): clicking `qty` in set 1 after sorting `qty` in set 0 turns it descending / off instead of starting ascending. Same root cause as above.

## Not findings
- Single `Option<Asking>` (one pending sort at a time, newer click replaces older) is fine and matches the stale-drop criterion.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
