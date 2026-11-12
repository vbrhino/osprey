# F-08 implement r1
## Changed
- `src/ui/plan_view.rs`: findings list above the tree (`⚠ <warning> — <operator> on <object>`); click selects the operator (highlight + scroll, state in egui memory per statement; `show_plan` signature unchanged); skew badge `estimate off N×` on operator line and in list, only when `actual_rows` is Some and ratio > 10×; 3 new tests.
- `src/model/plan.rs`: QueryPlan-level `Warnings` (where the server puts `PlanAffectingConvert`, `MemoryGrantWarning`, `ColumnsWithNoStatistics`) are attached to the first root operator; 1 new test.
- `tests/live.rs`: live test on 14330, actual plan of `WHERE v = N'x'` on varchar column carries `PlanAffectingConvert` (passed).
## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1102 lib tests pass). Live test passed on 14330.
## Open
- Plan-level warnings have no operator of their own; shown on the first root (judgement call, keeps public signatures).
- Skew threshold kept as existing `rows_are_off` (strictly beyond 10×, either direction).

KANBAN-DONE F-08
