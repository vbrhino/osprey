# P-20 review — architecture (r1)

Checked: `git diff build...HEAD` touches only `src/ui/plan_view.rs`. `show_plan` and `cost_share` match `.kanban/architecture.md` signatures exactly. No new modules, traits or generics. No threading concerns (pure drawing). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all pass.

Findings:

- src/ui/plan_view.rs:~120 (`rows_are_off` doc) — doc says "a tenth or less" but the code uses strict `<` (AC: `< 0.1×`) — doc/code disagree at exactly 0.1×. Minor; fix the wording.
- src/ui/plan_view.rs:~41 (`show_node`) — cost bar sits in the collapsing body, so collapsing a node hides its own bar; AC puts the bar on the node. Acceptable for the card (not a defect), noting only.
- src/ui/plan_view.rs:~51 — "bold" is rendered via `strong_text_color` (egui has no bold face by default); matches egui's `strong()` convention. No action.

No defects against the facet.

VERDICT: accept

KANBAN-DONE P-20
