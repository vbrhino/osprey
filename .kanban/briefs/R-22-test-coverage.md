# Review brief R-22 — facet: test-coverage

You review ONE facet of card R-22. You do not fix anything; you do not commit.

## The card
## Story

As a user of databases with thousands of tables, I want the object tree to stay smooth, so that a schema with 10 000 tables does not slow down every frame.

## Scope

- `src/ui/explorer.rs`

## Out of scope

- other trees

## Acceptance criteria

- [ ] `show` no longer clones nodes or removes and re-inserts map entries per frame (borrow instead; `src/ui/explorer.rs` ~224-231)
- [ ] a long object list under one node is drawn with `ScrollArea::show_rows` (or an equivalent that lays out only visible rows)
- [ ] all existing explorer tests pass unchanged
- [ ] `explorer_10k` p95 ≤ 4 ms (baseline 20,5 ms); report before/after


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

# R-22 review — test-coverage, round 2

Ran: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` — green. Diff: `src/ui/explorer.rs` only. Four new tests: `a_long_object_list_scrolls_to_its_last_row`, `a_filter_on_a_long_list_draws_the_rows_it_keeps`, `expanding_a_table_keeps_the_other_tables_of_its_branch`, `a_long_column_list_scrolls_to_its_last_column`.

## Round-1 findings

1. NOT FIXED — src/ui/explorer.rs:1252 (`a_long_object_list_scrolls_to_its_last_row`) — still only positive assertions (`table 0` at top, `table 999` after scroll). A `show_rows` that draws all 1000 rows passes. No test asserts `table 999`/`table 500` is absent at the top or `table 0` absent after the scroll. Criterion 2 ("lays out only visible rows") still has no failing-test guard. The filter test's `!contains("table 0")` checks the filter, not windowing. Same gap in the column test (1339).
2. PARTLY FIXED — `Node::Columns` is covered (1339). The favorites list (`show_starred`, l.349-365) is still not exercised with a long list; the implement report claims a "windowed starred list" test, but none exists in the diff (`named(` is used only at 1256/1282/1344).
3. FIXED — filter + long list test (1278) asserts first kept, last kept, dropped row absent.
4. NOT FIXED — `show_rows` (l.~550) and the new `spans` (l.464) have no test of their own. Uncovered: mid-scroll (top spacer `above`), viewport starting mid-row, `total == 0`, and above all `spans` with an open row inside a long objects list (the new open-row-height logic). In the column test the outer list has two rows, so a wrong or ignored `spans` still passes; a wrong span would give a wrong scroll length or skip/duplicate rows after an open table. Dropping `add_space(above)` still passes.
5. FIXED — `expanding_a_table_keeps_the_other_tables_of_its_branch` asserts the sibling `Invoices` survives, with the parent's items taken.
6. N/A — criterion 4 is a measurement. Implement r2 report gives before 30,4 ms / after 0,2 ms p95 (budget 4 ms). Unit tests not expected.

## New defects from the fix
- None. The new tests are meaningful; the gaps above are the original ones left open.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
