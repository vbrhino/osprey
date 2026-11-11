# F-10 implement r1

## Changed
- `src/model/plan.rs`: `Plan.properties` (`PlanProperties`: memory grant, DOP, CE version, parsed from showplan); `diff_plans` → `PlanDiff` (`OperatorRow` pairs by tree position, `PropertyRow` table: cost, est. rows, memory grant, DOP, CE); `PlanDiff::is_identical`. 4 tests (identical, seek vs scan, missing subtree, properties).
- `src/ui/plan_view.rs`: `show_compare`, `NO_DIFFERENCES`, `DIFFERS`; property grid + operator grid, differing pairs marked `≠` in warn colour.
- `src/ui/app/plan_compare.rs` (new): "Compare with…" menu (other tabs with plans, or a file), `Compare` state, close button.
- `src/ui/app/plan_file.rs`: `read_plans`, `plans_in` (shared with open). `app.rs`, `view.rs`, `export.rs`, `run.rs`: state field, menu, display, reset on tab switch / new run.
- `src/ui/tabs.rs`, `plan_view.rs` tests: `Plan` literal gained `properties` (outside boundaries, mechanical).
- `src/ui/app/tests/plan.rs`: 1 test, live plan vs file (identical → "No differences"; seek vs scan → `≠`).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1149 passed).

## Open
- Operators pair by position; an operator inserted early shifts later pairs (documented on `diff_plans`).
- Statements pair by index; extra statements on one side are not shown.
- No signatures for compare existed in architecture.md; public names are mine.

KANBAN-DONE F-10
