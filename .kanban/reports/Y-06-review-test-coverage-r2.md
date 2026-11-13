# Y-06 review — test-coverage, round 2

`cargo test -q --lib`: green (1534 tests). Re-ran the round-1 mutants in a scratch copy (project untouched). Each one now fails a test.

| r1 finding | status | killed by |
|---|---|---|
| grid.rs:159 Shift keeps old range / Ctrl+Shift adds | fixed | `shift_replaces_ctrl_shift_adds_and_ctrl_click_moves_the_anchor` (also kills "Ctrl+Shift replaces") |
| grid.rs:429 cell click drops pick | fixed | `a_cell_click_or_an_arrow_key_drops_the_row_pick` |
| grid.rs:261 arrow key drops pick | fixed | same test |
| grid.rs:246 pick dropped on sort/shape change | fixed | `a_pick_does_not_survive_a_new_sort` |
| grid.rs:682 menu Copy / Copy with header | fixed | `the_row_menu_copies_with_and_without_header` (swapped flags fail) |
| grid.rs:167 anchor after Ctrl-click | fixed | the shift/ctrl test (skipping the anchor update fails) |

No new defect from the fix. The new helpers `click_cell` and `click_number` are used by tests that fail on a real bug.

Optional, not blocking, code unchanged since r1: the menu entries on a cell or block pass `view.order` and the block path to `copy_menu`. A mutant that passes `None` as order in the row-number menu survived. The same order logic is covered through Ctrl+C.

VERDICT: accept

KANBAN-DONE Y-06
