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

KANBAN-DONE Y-06
