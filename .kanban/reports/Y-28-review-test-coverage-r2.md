# Y-28 review — test-coverage (r2)

`cargo test -q` passes (1682 passed, 0 failed).

r1 findings:

- Alt+Enter end to end — fixed. `alt_enter_in_the_palette_shows_the_object_in_the_tree` (app/tests/tree.rs) now drives Ctrl+P, typing and Alt+Enter through `show_panels` and `show_search`. It asserts the palette is open before the key and closed after it, and the row on screen. It also asserts the row is painted in the highlight band. It would fail if the key wiring, the palette closing, the Reveal hand-off or the `request_repaint` broke.
- Palette closes — fixed. The palette.rs Alt+Enter test now checks that nothing is drawn after the key, which catches `Reveal` added to `keeps_palette`.
- Highlight at app level — fixed (the band check above, with colour tolerance `near`).
- Grouped-view chip — fixed (`a_revealed_row_lights_the_kind_the_grouped_view_lists`).
- Tables chip in the filtered view — fixed (`a_revealed_table_lights_the_tables_chip_of_its_schema`, with the chip switched off first).
- Hidden group — fixed (`a_revealed_schema_opens_the_hidden_group`).
- The branch is the user's again after the reveal — fixed (`a_branch_collapses_again_once_its_row_was_revealed`).
- A wish that cannot land is spent — fixed for a schema the answer lacks (`a_reveal_the_answer_cannot_hold_is_spent`). `reset` clearing the reveal is covered.
- Early returns in `apply_palette_action` — still untested. The r1 review rated this low risk. It is not a defect.

No new defect from the fixes. The new `marked` refactor is still covered by the glyph/colour test.

VERDICT: accept

KANBAN-DONE Y-28
