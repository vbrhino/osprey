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

# T-08 review — test coverage (r2)

Delta since r1: `cb3cd5c`. It shortens two test comments and changes the hscroll check in `examples/perf_frames.rs:295` from `first > 0` to `first > frames`. `cargo test -q` is green. `grid_wide_hscroll` p95 is 1.8 ms.

The new hscroll check is sound: at 300 pt per frame and columns of at least 32 pt, the first visible column index far exceeds the frame count. It adds no new defect.

## r1 findings

1. `src/ui/grid.rs:401` / `:389`: `visible_columns` and `column_lefts` still have no table test. The edge cases are still untested: a column only partly visible at either edge, a view starting exactly on a column boundary, a view past the last column, and zero columns. **Not fixed.**
2. `src/ui/grid.rs:1336` (`an_arrow_to_a_column_out_of_view_scrolls_it_into_view`): the assertion is unchanged, `(0.0..1_200.0).contains(&(cell.x + 50.0))` on the centre of the label. A column 11 with its right edge clipped by up to about 40 pt still passes. **Not fixed.**
3. `src/ui/grid.rs:420`: dragging narrower than `MIN_COLUMN_WIDTH` is still untested. **Not fixed.**
4. `src/ui/app/view.rs:641`: still no app-level test for drag persistence. This was optional, so it does not block.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
