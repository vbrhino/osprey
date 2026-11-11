# Review brief S-03 — facet: code-guidelines

You review ONE facet of card S-03. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want an index tab to remember its search, filters and order, so that refining a search is quick.

## Scope

- `src/ui/tabs.rs`: `Tab.index: Option<IndexQuery>`, `open_index` builds `IndexQuery::new`, an edited editor text detaches the tab (as table tabs)
- `src/ui/index_tree.rs`: `fields(index)`

## Out of scope

- app wiring (S-04)

## Acceptance criteria

- [ ] `open_index(p, "orders")` → tab titled `orders` with editor text = `IndexQuery::new("orders").console(&empty)` and `index == Some(query)`; reopening focuses it and keeps search/filters/order
- [ ] when the editor text differs from the query's console text after a frame, `index` becomes None (tested like the table tab case)
- [ ] `IndexTree::fields("orders")` returns the loaded field items (dotted names, type in `detail`) after their `EsListed`, None before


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
