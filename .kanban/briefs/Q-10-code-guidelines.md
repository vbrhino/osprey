# Review brief Q-10 — facet: code-guidelines

You review ONE facet of card Q-10. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want a table I open to get its own tab, reused when I open it again, so that browsing tables never overwrites the query I am typing.

## Scope

- `src/ui/tabs.rs`: `Tab.table`, `Tab.order`, `Tabs::open_table`
- elsewhere only the compile fix the signature change forces (callers, struct literals, test helpers)

## Out of scope

- profile binding (Q-14)
- running the query (Q-24)

## Acceptance criteria

- [ ] `open_table` adds a tab titled `schema.table` with the editor text `query.sql()` and `table: Some(query)`, makes it active and returns its index
- [ ] opening the same database/schema/table again focuses that tab (no second tab), keeps its filters and order
- [ ] a different table opens a second tab; a free query tab is never reused for a table
- [ ] when the editor text of a table tab no longer equals its `TableQuery::sql()` after a frame, `table` becomes None (pure check in a `Tab` method, tested)
- [ ] `start` clears `order`; the tab's local sort survives switching tabs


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
