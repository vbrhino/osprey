# P-19 implement r2

Rework of the test-coverage findings. Only `src/model/plan.rs` changed, and only its
`#[cfg(test)] mod tests` — the implementation is byte-identical to r1 (`git diff` hunks all inside
`mod tests`).

## Findings → what covers them now

| # | finding | now covered by |
| --- | --- | --- |
| 1 | no RelOp three levels deep; nearest-stop untested | `ESTIMATED` is Hash Match → (Clustered Index Scan, Nested Loops → (Table Scan, Clustered Index Scan)), nested inside `<Hash>`/`<NestedLoops>`. `children_are_the_nearest_relop_descendants` asserts 2 children at the root, 2 at the mid-level Nested Loops, 0 at a leaf; `own_cost_is_the_subtree_cost_minus_the_children` now also asserts the mid-level node (subtree 2.5, own 0.5) |
| 2 | one warning, only on the root | root has `<PlanAffectingConvert ConvertIssue=… Expression=…/>` then `<NoJoinPredicate/>` (order asserted); the Table Scan carries `<UnmatchedTableIndexHint/>` while its parent Nested Loops has no `Warnings` element at all → parent stays empty; the other scan has `<Warnings />` → empty. All in `warnings_are_the_child_element_names` |
| 3 | only a trailing absent part | `object_joins_the_parts_it_has` (full path, scan without Index, join with no `Object` → None) plus new `object_takes_only_the_first_object_child`: no `Database` → `[dbo].[orders].[PK_orders]`, no `Schema` → `[example].[orders]`, two `Object` children → first one wins, `Object` naming no known part → `None` |
| 4 | counter without `ActualRows`, `RunTimeInformation` without counters | new `actual_rows_without_a_row_count_or_without_counters`: → `Some(0)` and → `None` |
| 5 | `StmtSimple` without `QueryPlan`; document without `StmtSimple` | new `statements_without_a_plan_and_documents_without_statements`: `SET NOCOUNT ON` → one `Plan`, `roots` empty; `<ShowPlanXML><BatchSequence /></ShowPlanXML>` → `Ok(empty)` |
| 6 | fixtures trimmed, not real shape | `ESTIMATED`/`ACTUAL` now carry `OutputList`/`ColumnReference`, `MemoryGrantInfo`, `OptimizerHardwareDependentProperties`, `StatementSetOptions`, and the usual `NodeId`/`EstimateCPU`/`AvgRowSize`/`EstimateRebinds`/`EstimatedExecutionMode`/`Storage` attributes; children sit inside the operator element (`Hash`, `NestedLoops`, `Parallelism`) |
| 7 | prefixed path only half walked | `elements_are_matched_by_local_name` asserts `object`, `actual_rows` and `warnings` through the `sp:`-prefixed document as well |

Tests: 13 (was 10). Edge cases that do not belong in the two fixtures use a small `showplan(…)`
helper that wraps operator XML in a one-statement document; the two fixtures stay hand-written full
documents.

## Mutation-checked (each mutation fails, restored after)

- `rel_ops` flattens all RelOp descendants instead of stopping → `children_are_the_nearest_relop_descendants` (4 vs 2) and `own_cost_is_the_subtree_cost_minus_the_children` fail.
- `warnings` over `descendants()` → `warnings_are_the_child_element_names` fails.
- `child` takes the last match → `object_takes_only_the_first_object_child` fails.
- `object` keeps absent parts as empty segments → both object tests fail.
- `actual_rows` returns `Some(0)` without counters → `actual_rows_without_a_row_count_or_without_counters` and `actual_rows_sums_the_threads` fail.
- `parse_showplan` drops statements without a plan → `statements_without_a_plan_and_documents_without_statements` fails.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy `Finished`, no warnings; `350 passed; 0 failed; 3 ignored` (13 of them `model::plan`),
integration and example targets ok.

## Committed

`c1a42b8 P-19: cover the nested, partial and empty corners of the showplan parse` on `kanban/P-19`
(not pushed).

## Open

- Nothing outside `src/model/plan.rs`; `Cargo.toml` untouched (`roxmltree =0.21.2` already pinned).
- `DeferredCompile`, `Statements` inside `Trigger`/`Proc` and per-statement `StatementId` are still
  not modelled — not needed by P-20.
- Fixture XML is hand-written in the real schema shape, not captured from a server (no live server is
  reachable from this board); attribute names follow the showplan schema.

KANBAN-DONE P-19
