# Y-21 review — test-coverage (r2)

Re-review of c017774 against the r1 findings. `cargo test -q` passes.

1. Favourite menu path — fixed: `the_schema_menu_marks_a_schema_favourite_and_removes_it` clicks `Favorite schema` (expects `Some(Favorite)`) and `Remove favorite` (expects `None`).
2. Hidden below Other — fixed: `hidden_schemas_sit_below_the_other_schemas` asserts favourite < Other < Hidden by y.
3. Empty Other guard — fixed: `a_database_without_unmarked_schemas_gets_no_other_schemas_branch`.
4. `reload_favorites` partial failures — fixed: both half-failing reads and the both-fail case (stars named, one message) are tested.
5. Unknown mark word — fixed: `a_mark_this_build_does_not_know_is_left_out` (table recreated without CHECK).
6. Per-database lookup — fixed: same test marks `staging` hidden in another database and asserts it shows in `Sales`.
7. Refused unmark — fixed: the refusal test now also sends `mark: None` and asserts status and unchanged tree.

New defects from the fix: none found. The `schema_menu` closure refactor is covered by the new and existing menu tests; `set_schema_mark` now only sets the error when the profile is active (same rule as `reload_favorites`), no test needed beyond existing.

VERDICT: accept

KANBAN-DONE Y-21
