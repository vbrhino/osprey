# Q-03 review — test-coverage, round 2

Checked commit d6d6cf0; fmt, clippy -D warnings, tests green (626 passed).

Round-1 findings:
- explorer star untested — fixed: `panels.rs` `a_starred_table_shows_its_star_in_the_tree` finds the `★ Favorites` header and the `★Invoice` row label.
- Copy menu no positive test — fixed: `export.rs` `the_copy_menu_is_drawn_with_its_icon_and_a_click_copies_the_format`.
- menu labels restated production `menu_label` — fixed: literals built from icon consts + caret in export.rs and plan.rs.
- tab close count — fixed: `tabs.rs:706` asserts one `icons::X` per tab.

New defects from the fix: none. Test count rose by 2 (new tests answering round 1), not a defect.

VERDICT: accept
KANBAN-DONE Q-03
