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

# T-08 review — test coverage (r1)

Checked: `git diff build...HEAD` (3 commits). `cargo test -q` passes. Perf in release: `grid_wide_scroll` p95 1.77 ms, `grid_wide_hscroll` p95 1.74 ms, both under the 8 ms budget. UAT (`tests/uat`) needs live databases, so it was not run.

AC coverage:
- AC1 (perf): met by the measurement above. `the_wide_grid_scenario_scrolls_right` only proves that the scenario scrolls. That is enough for its purpose.
- AC2 (dragged width kept): `a_dragged_width_survives_scrolling_the_column_out_and_back` would fail if the width stopped living in `widths` or came back on the wrong column. Good.
- AC3 (arrow to an off-screen column): covered, but the assertion is weak (finding 2).

## Findings

1. `src/ui/grid.rs:401` (`visible_columns`) and `:389` (`column_lefts`) — these pure helpers have no direct test. The edge cases are untested:
   - a column only partly visible at the left or right edge;
   - a view that starts exactly on a column boundary;
   - a view past the last column;
   - zero columns.

   Why it matters: an off-by-one in either `partition_point` predicate (`<=` vs `<`, or using start instead of end) would leave out the partly visible edge column and leave a blank strip on screen. No current test fails for that:
   - `:820` only checks that fewer than 20 cells are drawn.
   - The arrow test and the drag test both settle on fully visible columns.

   The brief exempts `show*`, not its pure helpers. Add a table test on `visible_columns(&column_lefts(..), Rangef)` covering those cases.

2. `src/ui/grid.rs:1340` (`an_arrow_to_a_column_out_of_view_scrolls_it_into_view`) — the check `(0.0..1_200.0).contains(&(cell.x + 50.0))` does not prove what its message says ("the whole of column 11 is on screen"):
   - `center("v11")` is the centre of a left-aligned label (about left + 10), not the centre of the column.
   - The lower bound of 0 can never fail.

   So a column with its right edge clipped by up to about 40 pt still passes. That would catch an error in the scroll target of `spacing` size, or other small offsets in `columns_left`/`lefts`. Assert instead that the column's right edge is ≤ 1200, i.e. the label's left edge plus the column width minus padding. A rule x from `drawn.rules` works too.

3. `src/ui/grid.rs:420` — the minimum clamp on a drag (dragging narrower than `MIN_COLUMN_WIDTH`) is untested. If the clamp is removed, `widths` holds a negative or tiny value. Drawing still clamps it, so the screen looks right, but the next drag wider has to make up the hidden deficit first, and the handle feels stuck. A test that drags column 0 left by about 200 and asserts `widths[0] == MIN_COLUMN_WIDTH` would catch this.

4. `src/ui/app/view.rs:641` — no app-level test shows that a drag reaches `self.widths[index]`. If the drag landed in the `flat` fallback, or in a copy of the widths, it would be dropped every frame and the grid test (which owns its own `widths`) would still pass. This is low risk because the plumbing is two lines. Optional.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
