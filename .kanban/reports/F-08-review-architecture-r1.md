# F-08 review — architecture (r1)

Scope held: only `src/model/plan.rs`, `src/ui/plan_view.rs`, `tests/live.rs`. No new public items; `show_plan`/`cost_share`/`parse_showplan` signatures unchanged. No Cargo/lib/mod edits. fmt, clippy `-D warnings`, `cargo test -q` green. No threading concerns (pure UI/parse code).

Findings:
- src/ui/plan_view.rs:~150 (`show_node`) — `response.response.scroll_to_me(None)` runs every frame while an operator is selected — the user cannot scroll away from the selected operator in the enclosing scroll area; the view snaps back until another selection is made. Scroll only on the frame the list entry was clicked (e.g. return the click and scroll once, or clear a "pending scroll" flag in the temp data).
- src/ui/plan_view.rs:~32 — selection key is `("plan-selection", plan.statement)`: two statements with identical text in one batch share a selection. Minor; key on the plan's position instead if cheap. Not a blocker.
- src/model/plan.rs:~113 — plan-level warnings (`PlanAffectingConvert`, `MemoryGrantWarning`, `ColumnsWithNoStatistics`) are attached to the first root; the list then names the first operator for them, which is imprecise but the only operator-less home without a new field (architecture fixes `Plan`'s shape). Acceptable; documented in the doc comment.

VERDICT: rework
KANBAN-DONE F-08
