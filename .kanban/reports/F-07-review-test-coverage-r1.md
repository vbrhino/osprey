# F-07 review — test-coverage, round 1

`cargo test -q` passes.

Criteria:
- Banner, impact, several hints, none without: covered. Parser test (`src/model/plan.rs:~440`) and UI test (`src/ui/plan_view.rs:~500`).
- DDL order on a fixture XML: covered. The fixture lists the ColumnGroups out of order, so the test fails if the code follows element order.
- Copy only: covered. `the_copy_button_copies_the_ddl` clicks the button and asserts the clipboard text equals the DDL. No execute path exists.

Findings (minor, none a defect in an acceptance criterion):

- src/model/plan.rs:~100 `missing_indexes` — "a group without a `MissingIndex` is skipped" has no test. A change from `filter_map` to a default/`unwrap` would panic or emit an empty hint, and no test would fail. Add a group with no `MissingIndex` to `HINTS` and assert the count.
- src/model/plan.rs `ddl()` — the INCLUDE-empty branch is tested only through the second hint. The no-equality case (inequality-only keys) and the no-key case are untested. The latter yields `ON t ()` and an index name of `IX_t`, which is invalid DDL. Decide the behaviour and pin it with a test.
- src/model/plan.rs `index_name` — sanitising (`[`/`]` dropped, other characters turned into `_`) and the 128-character cut are untested. The only fixture uses plain names. A table or column with a space or a `]` is the likely real bug. Add a unit test with such a name and a long-name case (truncation must keep the name within 128 characters).
- src/model/plan.rs `usage` — the `eq_ignore_ascii_case` branch is untested (the fixture is upper case only). Low value.
- src/model/plan.rs `table` — only the `Schema` + `Table` case is tested. An absent `Schema` (documented as "absent parts left out") is not.
- src/ui/plan_view.rs `every_hint_is_listed_with_impact_and_ddl_and_none_without` — asserts `([customer_id])` is drawn. The test cannot tell whether the full DDL is shown or only the key list. Low risk. The copy test pins the DDL string itself.

VERDICT: accept
KANBAN-DONE F-07
