# F-08 review — code-guidelines, round 1

Checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all pass. No `#[allow]`, no dead code.

Findings (minor, non-blocking):
- src/ui/plan_view.rs `findings()` — `node.warnings.iter().cloned()` and `operator.clone()` allocate a `String` per finding, and `findings()` reruns every frame. Borrowing (`Finding<'a> { what: Cow<'a, str>, operator: &'a str }`) would avoid it. Cold path, small plans: taste only.
- src/ui/plan_view.rs `findings()` / `show_node()` — the depth-first numbering is implemented twice and must stay in step. A shared index on `PlanNode` or one traversal helper would remove the coupling. Taste only.

VERDICT: accept

KANBAN-DONE F-08
