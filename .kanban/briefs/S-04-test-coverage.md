# Review brief S-04 — facet: test-coverage

You review ONE facet of card S-04. You do not fix anything; you do not commit.

## The card
## Story

As a user who is no Elasticsearch expert, I want to search an index by typing words and clicking filters, so that I find documents without writing a query.

## Scope

- `src/ui/app/**`: index tabs show the filter bar with the search box; actions build and run the request

## Out of scope

- aggregations UI
- saving searches

## Acceptance criteria

- [ ] opening an index asks `ListFields` for it when the tree has no fields yet; chips use the mapping type (`operators`)
- [ ] search box + Enter, or Apply: the editor gets `query.console(types)` and it runs; a translator error shows in the status line and sends nothing (tested)
- [ ] header click on an index tab cycles the server order and re-runs; on a text field without keyword the status says so (tested)
- [ ] header menu `Filter on column` adds a chip with the type's default operator and focuses it; cell menu Filter on this value / Exclude add Equals / NotEquals and run (tested with a fake ES handle)
- [ ] a UAT scenario `finding_paid_orders_of_one_customer_without_a_query`: open `shop-orders-2026`, add chip `customer_id = 42` and `status` = `paid`, Apply → the status shows the hit count and every visible `status` cell reads `paid`; then type `Gent` in the search box of `shop-customers` → only customers in Gent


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
