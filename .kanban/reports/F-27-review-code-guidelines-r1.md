# F-27 review — code-guidelines (r1)

fmt, clippy `-D warnings`, tests: all green. No `#[allow]`, no dead code.

Findings (minor, taste-level):
- src/es/profile.rs:136-146 — `push_node` builds four `String`s per cell (`shard.to_owned()`, `format!`, `description.to_owned()`) then copies into the arena; write straight into `out` (`write!`/`push_str`) instead — avoidable allocation per node.
- src/es/profile.rs:120 / 158 — `let _ = set.push_cell(..)` swallows `CapacityError`; matches existing reply.rs:43 usage, so consistent, not a defect.
- src/es/reply.rs:617-619 — test calls `shape(...)` twice with the same input; bind once.
- src/es/profile.rs:57-63 — `asks_profile` reparses the body JSON that `with_profile` just produced; acceptable cost (once per run), noting only.

VERDICT: accept

KANBAN-DONE F-27
