# A-04 review — code-guidelines (r1)

Checked `git diff build...HEAD` (src/ui/app/ai.rs, src/ui/app/tests/ai.rs). `cargo fmt --check` and `cargo clippy --all-targets -D warnings` are clean. The brief has no `## Standards` section, so only the listed Rust idioms were judged.

Findings: none actionable.

- `ai.rs` `ai_local_only`: `Option::and_then` + `is_none_or` encodes fail-closed in one expression; no clone, no allocation, no `#[allow]`.
- `&mut self` follows from `tabs.active()` returning `&mut Tab`. The hoisted `local_only` bindings are required by the borrow checker (`&self.ai_providers` is borrowed in the same expression), not dead code.
- Tests: no dead code, no clippy silencing. The `connect_local_only` and `the_local_only_rule_refuses_nothing_else` profile loops are a small duplication, below the rework bar.

VERDICT: accept

KANBAN-DONE A-04
