# Review brief U-02 — facet: test-coverage

You review ONE facet of card U-02. You do not fix anything; you do not commit.

## The card
## Story

As a user who starts the app small and then maximises it, I want the panels and columns to grow with the window, so that the extra space is used.

## Scope

- side panels keep their width as a fraction of the window (resizing by hand stores the new fraction)
- grid column widths: columns that were never resized by hand fill the extra width of the grid when the window grows

## Out of scope

- persisting layout across restarts (fine if it already happens)

## Acceptance criteria

- [ ] kittest: start at 900×600, resize to 1800×1000 → the left and right panels and the editor/grid area all grow (widths compared before/after)
- [ ] a panel resized by hand keeps its new fraction after a window resize (test)
- [ ] a grid opened at 900 px wide fills a 1800 px window after the resize, unless the user resized a column (test)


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

# U-02 review — test-coverage, round 2

`cargo test -q layout`: 5 pass.

Round-1 findings:

- Right panel not dragged — fixed. The drag test loops over both panels and asserts the drag moved the width.
- `fit.base != widths` reset untested — fixed. `a_new_result_fills_the_window_again_after_a_column_was_dragged` swaps in a 4-column result after a drag and asserts it fills the room.
- Column-drag test did not assert the drag took effect — fixed (`dragged < before - 10`).
- AC sizes 1800×1000 — fixed.
- Unfixed: src/ui/grid.rs:146 — `stretched` still has no unit test. `grid.rs` has a `mod tests` (line 531) but nothing touches `stretched`. Zero-sum guard, `.max(1.0)` (never narrower than sampled), empty slice and proportional scale are only reached through the grow case. A change to `.max(1.0)` or to the guard passes all five kittests. Add a unit test next to the helper.

New defects from the fixes: none.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
