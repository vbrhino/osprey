# P-19 implement r1

## Changed

- `src/model/plan.rs` (only file, 366 lines): `PlanNode`, `Plan`, `parse_showplan` exactly as in
  `.kanban/architecture.md`, plus private helpers `rel_ops`, `node`, `object`, `actual_rows`,
  `warnings`, `child`, `attribute`, `number`.

How each acceptance criterion is met:

| criterion | where |
| --- | --- |
| one `Plan` per `StmtSimple`, `statement`/`total_cost` | `parse_showplan` over `descendants()` filtered by local name `StmtSimple` |
| `RelOp` → node, children = nearest `RelOp` descendants | `rel_ops` stops descending at each `RelOp` (skips `<Hash>`, `<IndexScan>`, …) |
| `own_cost` = subtree − children, never < 0 | `node`: `(subtree_cost − children_cost).max(0.0)` |
| `object` from first `Object` child, absent parts left out | `object`: joins present `Database`/`Schema`/`Table`/`Index` with `.` |
| `actual_rows` = sum of `ActualRows` over `RunTimeCountersPerThread` | `actual_rows`: only this operator's own `RunTimeInformation` |
| `Warnings` children → element names | `warnings`: `tag_name().name()` of the element children |
| namespace matched by local name, invalid XML → `Err` | `has_tag_name("…")` with a bare name; `Document::parse` error mapped to `String` |

Tests (10, two hand-written fixtures: `ESTIMATED` = hash join of two scans with a `NoJoinPredicate`
warning and two `StmtSimple`s; `ACTUAL` = gather streams over a parallel scan with counters on two
threads). Each test names the bug it catches above it. Mutation-checked: dropping the recursion in
`rel_ops`, dropping `.max(0.0)`, and reading counters from all descendants each fail exactly one test.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy `Finished` with no warnings; `347 passed; 0 failed; 3 ignored` (10 of them the new
`model::plan` tests), plus integration/example targets all ok.

## Committed

`880a2f7 P-19: parse showplan XML into a plan tree` on `kanban/P-19` (not pushed).

## Open

- Nothing outside `src/model/plan.rs` was touched; `Cargo.toml` already pinned `roxmltree =0.21.2`.
- `DeferredCompile` / `StmtSimple` inside non-standard wrappers and per-statement `StatementId` are
  not modelled — P-20 (drawing) needs no more than what is here.
- `own_cost` is 0 for a node whose attributes carry no cost (e.g. a `Declare`/`Select` without
  `EstimatedTotalSubtreeCost`); P-20's cost bar divides by `total_cost`, so a zero-total plan shows
  empty bars — acceptable, no division by zero in this card.

KANBAN-DONE P-19
