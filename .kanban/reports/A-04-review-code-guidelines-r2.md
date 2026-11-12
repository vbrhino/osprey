# A-04 review — code-guidelines (r2)

Re-review. r1 had no actionable findings; checked the current `git diff build...HEAD` (src/ui/app/ai.rs, src/ui/app/tests/ai.rs). fmt, clippy `-D warnings` and tests are clean.

- `ai_local_only`: `and_then` + `is_none_or`, fail closed, no clone/allocation, no `#[allow]`. `&mut self` follows from `tabs.active()`; hoisted `local_only` bindings are borrow-checker driven, not dead code.
- Tests: no dead code, no clippy silencing. Profile-flag loops repeat across tests; below the rework bar.

No new defects.

VERDICT: accept

KANBAN-DONE A-04
