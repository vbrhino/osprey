# P-19 implement r3

The round-3 findings are the round-1 list verbatim (its line numbers — 10 tests, 367 lines — are the
r1 file). They were fixed in r2, commit `c1a42b8`. I re-checked every one against the current file,
found one genuine gap that none of them named, and closed it.

## Changed

- `src/model/plan.rs` (only file, tests only): `ESTIMATED` now has two `<Batch>` elements — the join
  statement in one batch, `SELECT DB_NAME()` in the next, as a script with a `GO` separator produces —
  and `one_plan_per_statement_with_its_own_cost` states that statements sit under `Batch`/`Statements`
  and that every statement of every batch yields its own plan, in document order.
  Commit `a77d6d9` (6 insertions, 2 deletions). Implementation unchanged since r1.

## Findings — where they are covered now

| # | finding | test (current line) |
| --- | --- | --- |
| 1 | RelOp three levels deep, nearest-stop | `children_are_the_nearest_relop_descendants` (319): Hash Match → (Clustered Index Scan, Nested Loops → (Table Scan, Clustered Index Scan)), child counts 2 / 2 / 0; `own_cost_is_the_subtree_cost_minus_the_children` (336) also pins the mid-level node (subtree 2.5, own 0.5) |
| 2 | several warnings in order, child warning not on parent, empty `<Warnings/>` | `warnings_are_the_child_element_names` (454): root `["PlanAffectingConvert", "NoJoinPredicate"]` (the first carries `ConvertIssue`/`Expression`); Nested Loops has no `Warnings` element while its scan has `UnmatchedTableIndexHint` → parent empty; sibling scan has `<Warnings />` → empty |
| 3 | missing leading/middle part, `Object` with no known attributes, first `Object` child | `object_joins_the_parts_it_has` (363) and `object_takes_only_the_first_object_child` (378): no `Database` → `[dbo].[orders].[PK_orders]`, no `Schema` → `[example].[orders]`, two `Object` children → first, `Object IndexKind="Heap"` → `None` |
| 4 | counter without `ActualRows`, `RunTimeInformation` without counters | `actual_rows_without_a_row_count_or_without_counters` (429): `Some(0)` and `None` |
| 5 | `StmtSimple` without `QueryPlan`, document without `StmtSimple` | `statements_without_a_plan_and_documents_without_statements` (301): one `Plan` with empty `roots`; `Ok(empty)` |
| 6 | real shape: `QueryPlan` siblings, `OutputList`/`ColumnReference` | both fixtures carry `OutputList`/`ColumnReference`, `MemoryGrantInfo`, `StatementSetOptions`, `NodeId`/`EstimateCPU`/`AvgRowSize`/`EstimateRebinds`/`EstimatedExecutionMode`/`Storage`; `OptimizerHardwareDependentProperties` in `ESTIMATED`; children nested in `Hash`/`NestedLoops`/`Parallelism` |
| 7 | prefixed path through object, warnings, actual_rows | `elements_are_matched_by_local_name` (468) asserts all three plus `physical_op` and `statement` |
| new | statements spread over several `Batch` elements | `one_plan_per_statement_with_its_own_cost` (286) — `ESTIMATED` now has two batches |

## Mutation-checked this round (each fails, restored after)

- only the first `Batch` traversed → `one_plan_per_statement_with_its_own_cost` and the rest fail.
- `rel_ops` flattens all RelOp descendants → children (4 vs 2) and mid-level own_cost fail.
- `warnings` over `descendants()` → warnings test fails.
- `child` takes the last match → `object_takes_only_the_first_object_child` fails.
- `actual_rows` returns `Some(0)` without counters → both actual_rows tests fail.
- statements without a plan dropped → `statements_without_a_plan_and_documents_without_statements` fails.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy `Finished`, no warnings; `350 passed; 0 failed; 3 ignored` (13 of them `model::plan`),
integration and example targets ok.

## Committed

`a77d6d9 P-19: put the second statement in its own batch, so plans are collected across batches` on
`kanban/P-19` (not pushed). Branch also carries `880a2f7` (r1) and `c1a42b8` (r2).

## Open

- Nothing outside `src/model/plan.rs`; `Cargo.toml` untouched (`roxmltree =0.21.2` already pinned).
- `DeferredCompile`, statements inside `Trigger`/`Proc`, and per-statement `StatementId` are not
  modelled — P-20 needs no more than what is here.
- Fixtures are hand-written in the real schema shape; no live server is reachable from this board
  (port 1433 is a tunnel to a client's server), so they are not captured showplans.

KANBAN-DONE P-19
