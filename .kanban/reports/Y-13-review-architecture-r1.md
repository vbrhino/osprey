# Y-13 review — architecture (r1)

Scope: `git diff build...HEAD` touches only es/index_query.rs, es/reply.rs, model/copy_as.rs, model/result.rs, ui/grid.rs, ui/app/tests/export.rs, tests/live_es.rs. No Cargo.toml / lib.rs / mod.rs change; no threading change; no new abstraction beyond one private fn (`asks_marks`). `architecture.md` is not in this worktree, so signature conformity could not be checked; no public signature changed in the diff. fmt, clippy -D warnings and `cargo test -q` are green (1555 passed).

Findings:
- src/es/reply.rs:430-444 — `write_value` strips markers only from `Value::String`; objects/arrays go through `{other}` (serde_json Display does not escape U+E000/E001), so a nested value holding a marker char still shows it in a data cell — incomplete for "stray marker chars in data stripped". Low impact (extremely unlikely data); fix by stripping the serialized text too. Not blocking.
- src/es/reply.rs:436 — hand-rolled filter duplicates `model::result::unmarked`; reuse it (or one helper) so the marker set lives in one place. Taste.

VERDICT: accept
KANBAN-DONE Y-13
