# Review brief F-12 — facet: test-coverage

You review ONE facet of card F-12. You do not fix anything; you do not commit.

## The card
## Story

As a developer, I want to copy cells straight into a query or a ticket, so that I stop hand-editing quotes.

## Scope

- grid selection menu `Copy as` → `IN (...)`, INSERT statements, Markdown table, JSON

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] NULLs become `NULL`, quotes doubled, numeric columns unquoted (tested)
- [ ] column order follows the grid; 100 000 cells copy without a UI stall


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

# F-12 review — test-coverage (r1)

Ran: clippy `-D warnings` clean, `cargo test` 1106 passed. Gaps below are missing tests, not failures.

## Findings

1. src/model/copy_as.rs:30 — `NUMERIC_TYPES` is only exercised with `int` and `float`. `decimal`, `numeric`, `bigint`, `money`, `real`, `tinyint`, `smallint` are untested, so deleting or typo-ing any entry passes. `smallmoney` is emitted by `sql_type_name` (src/db/worker.rs:1148) but is missing from the list, so it is quoted as `N'1.5'`. This breaks the "numeric columns unquoted" criterion for that type. Add a table-driven test over every numeric name `sql_type_name` can emit, plus a non-numeric case (`bit`, `datetime`, `varchar` holding "123") that must stay quoted.
2. src/model/copy_as.rs:46-47 — The Markdown and JSON arms have no test. Swapping the two formats, dropping `order`, or passing `None` for it passes all tests. Criterion "column order follows the grid" is checked only for INSERT. Add one test per arm, with an `order` and a NULL cell, asserting the exact output.
3. src/model/copy_as.rs:44 — `InList` with `Some(order)` is untested. The only order test is INSERT. The `source` mapping is shared, but a regression in the InList arm (e.g. `0..rows` without `source`) would pass. Also untested: `order` shorter than the row count (the `.min`), and an empty set (`IN ()` is invalid SQL; the behaviour is unpinned).
4. src/model/copy_as.rs:83 — The INSERT NULL / quote / numeric rules are covered only through one `Some(order)` fixture (NULL and int). Quote doubling in INSERT values and column-name quoting (`quote_ident` with `]` in a name) are not asserted. Add a case with `o'neil` and a column named `a]b`.
5. src/ui/app/export.rs:179-197 — `copy_set_as` has one test, for the InList happy path. The `COPY_MAX_ROWS` guard (sets `copy_error`, copies nothing) has no test, whereas `copy_set` has such tests (tests/export.rs:385, 404). Removing the guard would let a huge set be built on the UI thread, which is the "no UI stall" criterion. A successful call also never asserts that a stale `copy_error` is cleared. The test also uses the default `query_sql`, so the `insert_table` plumbing (`copy_set_as` with `Insert` names the table of the query) is untested at the app level.
6. src/model/copy_as.rs:196 — `a_hundred_thousand_cells_copy_fast` is a wall-clock assertion (<1s) in a debug build. It can flake on a loaded CI machine, yet it would not catch a moderate regression (e.g. 5x slower). It covers only InList, not INSERT (100 000 cells of a multi-column set), the heavier path. Prefer a structural check (output length/content for INSERT with many rows) over timing, or at least add INSERT at scale.
7. src/ui/grid.rs:257 — The context menu now opens for non-filterable sets too (the `if view.filterable` moved inside). The behaviour change (Filter entries hidden, `Copy as` shown) is not asserted anywhere. `show_*` is exempt, but whether a `Copy as` click yields `GridAction::CopyAs { kind, col }` for the clicked column is testable with egui_kittest, which is already a dev-dependency. Only the app side is tested (finding 5), so the grid→action mapping and the `view.rs:633` dispatch are unverified.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
