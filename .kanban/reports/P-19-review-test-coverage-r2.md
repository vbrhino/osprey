# P-19 review — test-coverage, round 2

`cargo test -q model::plan`: 15 passed. fmt and clippy (-D warnings) clean.

Round-1 findings:

1. nested RelOps — fixed. `each_level_keeps_only_its_own_children` (CHAIN: Sort → Nested Loops → Scan) asserts child counts 1/1/0; a flattening `rel_ops` gives the root 2 children and fails. Mid-level `own_cost` (3.0) asserted.
2. warnings — fixed. `warnings_are_the_child_element_names`: two warnings in order (attributed `PlanAffectingConvert` + `NoJoinPredicate`), child warning not on parent, empty `<Warnings />`.
3. object — fixed. `object_takes_only_the_first_object_child`: no Database, no Schema, two `Object` children, `Object` naming no part → `None`.
4. actual_rows — fixed. `actual_rows_without_a_row_count_or_without_counters`: counter without `ActualRows` → `Some(0)`; empty `RunTimeInformation` → `None`.
5. planless / statement-free — fixed. `a_statement_without_a_query_plan_is_a_plan_without_roots`, `a_document_without_statements_is_empty` (no batches and empty `Statements`).
6. fixtures — improved: `MemoryGrantInfo`, `OptimizerHardwareDependentProperties`, `OutputList`/`ColumnReference`, operator elements wrapping child RelOps. Accepted.
7. prefixed namespace — fixed. Test now also asserts `object`, `actual_rows`, `warnings`.

New defects from the fixes: none. New tests each pin a distinct plausible bug; no duplicates.

VERDICT: accept

KANBAN-DONE P-19
