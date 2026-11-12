# Review brief F-22 — facet: test-coverage

You review ONE facet of card F-22. You do not fix anything; you do not commit.

## The card
## Story

As a developer, I want to jump from a foreign key to its row and back, so that following data is a click.

## Scope

- table tab FK cell → `Go to referenced row` (parent table tab with filter chips); PK cell → `Referencing rows` per child table

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] a composite FK filters on all columns; a NULL FK shows no action (tested)
- [ ] the new tab shows its chips; works across schemas (live test)


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# F-22 review: test-coverage (r1)

Findings:

1. src/ui/app/tests/follow.rs (whole file) — the PK side, `Referencing rows` from `details.referenced_by`, has no app-level test. Every test uses `references` only. — A bug there (pairs swapped, wrong label, wrong target schema/table, `referenced_by` not iterated) goes unnoticed. This is half the card scope. Add: a tab whose details hold `referenced_by`, right-click a PK cell, click `Referencing rows: <tbl>`, assert the child tab, its chips on the child column, and the SQL.

2. tests/live.rs:~2960 — the live test only asserts `parent.referenced_by[0].table`, not its `pairs`. It does not check which column is "here" and which is "there" for the reverse direction. — A swapped pair order in the catalog query for `referenced_by` passes. Assert `pairs` of both directions, and ideally run the reverse query (child rows for parent 1,2).

3. tests/live.rs:~2945 — the acceptance criterion "the new tab shows its chips; works across schemas (live test)" is covered only through hand-built `TableQuery`/`Filter` and a hardcoded type "int". The live test does not go through `follows_of`/`follow_link`, so it does not test chips or the type name taken from the real result set. — The live test restates the unit logic; it catches little beyond the catalog schema name. Acceptable only if finding 2 is fixed or `follows_of` is fed the live details.

4. src/ui/app/follow.rs:46-70 (`add`) — untested branches:
   - a set missing one column of the key gives no entry (partial composite key);
   - column match is case-insensitive;
   - duplicate label gets `(key name)` appended;
   - `follows_of` returns nothing when details are not Ready, the tab is not a table tab, or the slot is not `Set`.
   — each is a plausible regression (a partial-key entry would filter on a column that is not there). Add a pure unit test on `follows_of`; the branches are cheap to assert.

5. src/ui/app/tests/follow.rs:35-52 — test 1 asserts `filters.len() == 2` but not the chips' columns/values. The SQL check covers the query, not that the tab's `filters` (the chips) match it. — chips could drift from the query unnoticed. Assert `table.filters` columns/values.

6. src/ui/grid.rs:1006 — the grid test never right-clicks a column outside `cols`, so `entry.cols.contains(&col)` is untested. — an entry showing in every column's menu passes. Add a one-column-outside case.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
