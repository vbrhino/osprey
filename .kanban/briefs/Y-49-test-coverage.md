# Review brief Y-49 — facet: test-coverage

You review ONE facet of card Y-49. You do not fix anything; you do not commit.

## The card
## Story

As the owner, I want the UAT scenarios green again, so that they keep proving the app on the seeded data after the tree redesign (Y-20 glyph labels, Y-24 no `Databases` row, Y-25 no `Tables` header).

## Scope

- `tests/uat/sql.rs` (and `tests/uat/support.rs` if a helper helps): open `demo_shop` and `orders` the way the tree draws them now (labels with their kind glyph, tables directly under the schema in the grouped view)
- a helper that finds a tree row by its name whatever glyph precedes it, so a later glyph change does not break the scenarios again

## Out of scope

- app code; the other UAT files unless they fail the same way

## Acceptance criteria

- [ ] `cargo test --test uat -- --ignored --test-threads 1` with the MSSQL/Redis/ES env of the working rules: all scenarios pass (today 3 fail: `browsing_a_table_shows_its_first_thousand_rows`, `filtering_orders_of_one_customer`, `sorting_orders_newest_first`, `No nodes found matching the query`)
- [ ] screenshots under `target/uat/<scenario>/` still written for every step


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
