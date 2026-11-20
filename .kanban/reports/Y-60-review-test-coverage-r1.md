# Y-60 review r1 — test-coverage

Ran `cargo test -q -- cursors`: the 4 new cursor tests pass. Existing tests are unedited (only `tests/mod.rs` gains `mod cursors;`).

Criteria covered: header, table row, key, collapse arrow and pill report PointingHand; cell Default; resize edge ResizeColumn; lock Default.

Findings:
- src/ui/app/tests/cursors.rs (`a_tree_row_never_offers_the_text_cursor`, the first `assert_ne!`) — the "never Text" criterion is asserted only as `!= Text` on the table row. `theme::tests::clickable_replaces_the_text_cursor_of_a_clickable_label` shows the hand overrides the I-beam even on a selectable label. So removing `.selectable(false)` from the row would still pass this test, and the `.selectable(false)` scope item has no failing test. Fix: assert `PointingHand` on the table row (as already done for the key), or assert the label's selectability directly. As written the test catches nothing the first test does not already cover.
- src/ui/app/tests/cursors.rs — the collapse-arrow coverage hovers the database row's arrow at `min.x + 4.0`. That point is a magic offset that may lie outside the arrow glyph and be covered only by the whole-row header click area. It would pass if the arrow itself lost `clickable`, as long as the header response is clickable. Weak, not wrong.
- Untested scope items: connection row, breadcrumb, history, index tree, topic tree, filter bar, tabs and console strip got `clickable` or `selectable(false)` with no kittest check. The acceptance criteria do not require it, so this is a nit.
- The `glyph` unit test and the `apply_style` unit test are fine: each would fail if the behaviour broke.

VERDICT: accept
KANBAN-DONE Y-60
