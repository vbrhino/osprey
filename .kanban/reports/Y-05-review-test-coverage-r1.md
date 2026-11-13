# Y-05 review — test-coverage r1

Checked: `cargo test -q` passes. Reverted `.header(header_height,` to `row_height` in a scratch copy (not the worktree): `a_header_label_lies_inside_its_cell` fails with `cut: ["right"]`. AC1 holds.

AC2 is covered by the existing `a_header_click_asks_to_sort_that_column` (grid.rs:1093) and `a_header_menu_offers_to_filter_that_column` (grid.rs:1289). Both still pass.

Findings:
- src/ui/grid.rs:1127 — the test checks every painted text against its clip rect, not only the headers. It still catches the bug, and only "right" fails because "left" is clipped at a different edge. The header label is never tied to its cell rect as the AC words it. Only a tighter assertion would catch a later change that moves the header clip (low, taste).
- "Same cause in the trees": `conn_tree.rs` and `details_view.rs` use no table header, so there is nothing to test. The card does not say so. Not a defect.
- AC3 (UAT PNG) is for the overseer, not a test.

No actionable defects.

VERDICT: accept
KANBAN-DONE Y-05
