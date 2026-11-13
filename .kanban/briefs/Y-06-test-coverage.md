# Review brief Y-06 — facet: test-coverage

You review ONE facet of card Y-06. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want to select one or more rows and copy them, so that I can paste results elsewhere.

## Scope

- #-cell click, Shift-click range, Ctrl-click toggle
- Ctrl+C copies rows (with header) or a block
- context menu Copy / Copy with header

## Out of scope

- export changes
- column selection

## Acceptance criteria

- [ ] kittest: click # of row 2, Shift-click # of row 4, Ctrl+C: clipboard holds header + rows 2-4 as TSV
- [ ] kittest: Ctrl-click # toggles a row in and out of the selection
- [ ] kittest: on a grid sorted descending, copying selected rows yields the rows as shown, not as stored
- [ ] kittest: a selected block of cells copies as TSV without header; one cell copies only its text
- [ ] kittest: with a text edit focused, Ctrl+C does not overwrite the clipboard with grid content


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

# Y-06 review — test-coverage, round 1

Ran `cargo test -q`: green (1530 lib tests). Mutation-checked each behaviour in a scratch copy (project untouched).

All 5 acceptance tests exist and each kills its mutants: dropping the `text_edit_focused` guard, ignoring `order`, merging non-contiguous runs, and the Ctrl+Shift+C order mapping all fail a test.

## Findings

- src/ui/grid.rs:159 — Shift-click does not clear the pick when Ctrl is not held. Mutant `if false` survived: no test does click 2, Shift-click 4, click 5 or Shift-click 1 and then checks that the old range is gone. A Shift range that always accumulates passes. Add a test: pick 2..4, then a plain Shift-click from a new anchor, and assert only the new range copies. Also cover Ctrl+Shift-click, which must add to the pick.
- src/ui/grid.rs:429 — a cell click must drop the row pick. Mutant that removes `pick.rows.clear()` survived. Ctrl+C then copies stale rows instead of the clicked cell. Add a test: pick rows, click a cell, Ctrl+C, assert the cell text.
- src/ui/grid.rs:261 — an arrow key must drop the row pick. Mutant survived. Same stale-copy risk. Add a test for it.
- src/ui/grid.rs:246 — the pick must be dropped when the shape or sort changes. Mutant `filter(|_| true)` survived. Without the filter, a pick made under sort A copies different rows after a re-sort or a new result set. Add a test: pick rows, change `order`/`sorted` (or the row count), Ctrl+C, assert the pick is gone.
- src/ui/grid.rs:682 — context-menu Copy / Copy with header (card scope) has no test. Mutant that swaps the two header flags survived. `copy_menu` is not a `show*` function; the logic `picked_text(.., Some(header))` is reachable through a pure helper. Add a test of `picked_text` for both header values on picked rows and on a block. It would also cover `Some(false)` on picked rows, which no test reaches. A kittest that opens the menu is better but optional.
- src/ui/grid.rs:167 — the anchor after Ctrl-click is not tested. Mutant that skips `self.anchor = row` in the toggle arm survived. Add a test: Ctrl-click 4, Shift-click 6, assert 4..6 is copied.
- src/ui/grid.rs:1843 — `command_click_toggles_a_row_in_and_out` asserts through Ctrl+C text only, so it mixes toggle and copy. This is acceptable; no change needed.

Not a defect: the block test (`a_block_copies_its_cells…`) covers a block and a single cell, but not a block under a sort order. The mapping is shared with the picked-rows path, so low risk.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
