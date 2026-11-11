# Review brief Q-24 — facet: test-coverage

You review ONE facet of card Q-24. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want a clicked table to open in its own tab where header clicks sort and filters narrow the rows on the server, so that I browse big tables correctly.

## Scope

- `src/ui/app/*.rs`: `OpenTable`, filter bar above the grid of table tabs, grid actions on table tabs

## Out of scope

- local sort of free query tabs (Q-25)
- profiles per tab (Q-15)

## Acceptance criteria

- [ ] `OpenTable` → `tabs.open_table(TableQuery::new(..))` and runs it through the normal run gate (tested: one `Execute` with the generated SQL)
- [ ] a table tab shows the filter bar; `Apply` regenerates the SQL into the editor and runs; a filter that `predicate()` refuses shows its message and sends nothing (tested)
- [ ] `FilterColumn(col)` adds `Filter::new(column, type_name)` and focuses its value box, sends nothing; `FilterValue` adds `Filter::on_value(..)` from the source cell and runs at once (tested)
- [ ] `Sort(col)` on a table tab calls `cycle_order` and re-runs (tested: the `Execute` SQL ends in `ORDER BY [c];` then `ORDER BY [c] DESC;`)
- [ ] the grid of a table tab is `filterable` and shows the sorted column from `TableQuery.order`


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
