# Q-16 review — test-coverage, round 2

Commit 7685c0b. `cargo test -q conn_tree`: 17 passed.

## r1 findings

1. Click on open profile asks nothing — fixed: `a_click_on_an_open_profile_asks_for_nothing` (name and arrow).
2. Folder collapse — fixed: `a_folder_hides_its_profiles_when_collapsed` (collapse and re-expand).
3. Environment pill — fixed: pill texts asserted in `a_row_carries_its_colour_its_lock_and_its_plugs`.
4. Menu entries mapped — fixed: `each_menu_entry_asks_its_own_action` covers New query, Connect, Edit, Duplicate, Delete, Disconnect.
5. Folderless menu asks `""` — fixed: `the_folderless_menu_asks_for_a_connection_in_no_folder`.
6. Mid-name and over-long filter — fixed: "rders", "dev", over-long filter cases added.
7. User-collapsed branch stays collapsed — fixed: `a_branch_the_user_collapses_stays_collapsed`.
8. Double-click on closed profile — fixed: fresh-context case in the double-click test.

## New defects from the fix

None. The `folder` &str / `ui.label(icons::LOCK)` refactors are behaviour-neutral and covered.

VERDICT: accept

KANBAN-DONE Q-16
