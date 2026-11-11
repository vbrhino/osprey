# Review brief Q-25 — facet: code-guidelines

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

Judge only this card's commits: `git diff build...HEAD`, against `## Standards` above and the brief's
Standards section. Idiomatic Rust: borrow instead of clone, no needless `String` allocation on hot paths,
`match` over chains of `if let`, no dead code, no `#[allow(..)]` to silence clippy.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
