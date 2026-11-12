# F-08 review — test-coverage (r2)

`cargo test -q`: green (1105 unit tests, 0 failed).

## r1 findings

1. Skew arithmetic and wording: fixed. `skew_is_a_rounded_factor_either_way_and_never_at_exactly_ten_times` covers overestimate (1000→10, "100×"), underestimate with rounding (3→100, "33×"), the zero side ("one side is zero rows"), and exactly 10× not flagged. It asserts the full list text.
2. Nested/multi-root numbering: fixed. `clicking_a_warning_deep_in_the_tree_selects_exactly_that_operator` clicks a grandchild under a second root and checks that only that operator is highlighted.
3. Plan-level warnings: fixed. `plan_warnings_add_to_operator_warnings_per_statement` checks that the operator's own warning is kept and the plan-level one appended, per statement, with `MemoryGrantWarning` and `ColumnsWithNoStatistics`. The "no RelOp" drop is still unasserted; minor, not a defect in tested behaviour.
4. The strict ">" threshold versus the card's "≥ 10×" is now pinned by the exactly-10× case. Overseer decision, not a test gap.
5. The explicit list text is now asserted in the skew tests.

No new defect found in the added tests.

VERDICT: accept

KANBAN-DONE F-08
