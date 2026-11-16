# Y-22 review — test-coverage, round 2

`cargo test -q` green (1625 passed). Fix commit: c48c814.

## Round-1 findings
1. Row 2 folder filter — fixed: `b-dev` (B/Dev) added; test asserts `dev` absent in A, and in B `dev` present, `prod` absent.
2. Closing last tab of a folder — fixed: `closing_the_last_tab_of_a_folder_drops_its_label`.
3. Remembered tab closed — fixed: `clicking_a_group_after_its_remembered_tab_closed_shows_its_first_open_tab`.
4. Folder click across environments — fixed: folder test now returns to `a-tst` after leaving A on Test.
5. Unbound tab, no environment row — fixed: `pills(...) == 0` replaces text absence.
6. Duplicate band width check — fixed: removed from the tabs test; app test keeps the panel-width assertion.
7. `(no folder)` constant — fixed: shared `NO_FOLDER`, test asserts against it.
8. `No connection` selected, folders still listed — fixed: `tabs_of_no_connection_are_a_group_of_their_own` (chosen/not chosen, A reachable, back to remembered tab).

No new defect in the added tests.

VERDICT: accept

KANBAN-DONE Y-22
