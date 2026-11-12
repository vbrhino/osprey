# F-08 implement r2
## Changed
- `src/ui/plan_view.rs`: scroll to the picked operator only on the click frame (was every frame); operator numbering no longer depends on a shared counter (a collapsed header skipped it): index = parent index + 1 + sizes of earlier siblings. Tests: skew factor both directions, rounding, zero side, exactly-10× not flagged; explicit list-text assert; nested/multi-root click selects exactly the grandchild.
- `src/model/plan.rs`: doc notes a statement without operators drops plan-level warnings; test for root keeping own warnings + per-statement lift.
## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` green (1105 lib tests).
## Open
- Selection key still the statement text (identical statements in one batch share a selection); not a blocker per review.
- Skew is strict (>10×), matching existing `rows_are_off` red rule; card says "≥ 10×" — overseer to confirm.
- Duplicate numbering in `findings()`/`show_node` remains (taste).

KANBAN-DONE F-08
