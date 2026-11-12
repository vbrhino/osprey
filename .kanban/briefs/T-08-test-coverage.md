# Review brief T-08 — facet: test-coverage

You review ONE facet of card T-08. You do not fix anything; you do not commit.

## The card
## Story

As a user of tables with hundreds of columns, I want scrolling under 8 ms per frame, so that wide tables are smooth.

## Scope

- `show_grid` takes `widths: &mut [f32]`; visible column range from the clip rect and cumulative widths; row number, leading spacer, visible columns `Column::exact`, trailing spacer; own resize handle writing to `widths`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] `grid_wide_scroll` p95 ≤ 8 ms at 200 columns; new `grid_wide_hscroll` ≤ 8 ms
- [ ] a test drags a column wider, scrolls it out and back, and finds the width kept
- [ ] arrow key to an off-screen column scrolls it into view (tested)
- [ ] UAT stays green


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

# T-08 review — test coverage (r3)

Delta since r2: `89fa1e5`. `cargo fmt --check`, `clippy -D warnings` and `cargo test -q` are all green.

## r1/r2 findings

1. `visible_columns` / `column_lefts`: **fixed.** `visible_columns_include_the_partly_visible_edges` is a table test that covers:
   - a column partly visible at either edge;
   - a view that starts and ends on a column boundary;
   - a view ending exactly where the next column starts;
   - a view starting in the gap between columns;
   - one point of the last column visible;
   - a view past the last column;
   - zero columns;
   - the minimum width applied in `column_lefts`.

   It would catch a `<=`/`<` swap in either predicate. For example, with `first` using `<`, `view(110,210)` gives `0..2` instead of the expected `1..2`.
2. Arrow-key assertion: **fixed.** The test now finds the vertical rule at the right edge of column 11, the first one after its header centre, and asserts it is at or before 1200. A clipped column now fails, and so does a missing rule (`is_some_and`).
3. Drag narrower than the minimum: **fixed.** `a_drag_narrower_than_the_minimum_stops_at_the_minimum` drags -200 and asserts `widths[0] == MIN_COLUMN_WIDTH`.
4. App-level drag persistence was optional and is still open. It does not block.

The extracted `drag_first_edge` helper keeps the original drag test's behaviour (it still asserts 160 and then the gap). No new defect.

VERDICT: accept


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
