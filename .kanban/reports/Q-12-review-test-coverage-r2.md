# Q-12 review — test-coverage (r2)

fmt, clippy -D warnings, cargo test: green (690 passed).

r1 findings:

- favorites row click — fixed: `a_click_on_a_starred_table_name_asks_to_open_it` (explorer.rs).
- view — fixed: `a_click_on_a_view_name_asks_to_open_it`; fixture answers `Views`.
- context menu — fixed: `right_clicking_a_table_row_opens_its_menu` asserts all four entries painted.
- name click does not toggle — fixed: the test loads the columns, closes the branch, then asserts `OrderId` is absent after the name click (catches a toggle on cached columns); also asserts the click emits only `OpenTable`.
- `panels.rs` handler — fixed: `a_clicked_table_name_lands_its_select_in_the_editor`.
- removed double-click — not pinned by a test; minor in r1, and the name-click test now asserts the click emits only `OpenTable`. Accepted.

New code since r1: `retry_toggled` now takes a `bool` (arrow `clicked()` for the object header). Covered by `the_arrow_retries_a_failed_column_list_once` (failure shown, no re-ask while open, toggle re-asks). No new defect found.

VERDICT: accept

KANBAN-DONE Q-12
