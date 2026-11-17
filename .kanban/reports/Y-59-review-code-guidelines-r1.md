# Y-59 review — code-guidelines, round 1

`cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` are clean. No `#[allow]` added.

Findings:
- src/ui/key_tree.rs:472-476 — `frame.open.insert(prefix.clone())` now runs every frame for every visible open folder; the old code guarded with `!contains` — a `String` allocation per open folder per frame on a hot path. Fix: `if open { if !frame.open.contains(prefix.as_str()) { insert(prefix.clone()) } } else { remove(prefix) }`.
- src/ui/index_tree.rs:981, src/ui/key_tree.rs:1262, src/ui/topic_tree.rs:1127 — `asked_focus` is the same ~20-line helper three times (only the tree type differs); duplication — move it to a shared test helper beside `focus_ids` in `ui/mod.rs`, taking the draw closure.
- examples/perf_load.rs:5-7 — doc paragraph re-wrapped badly ("frame scenarios and" on its own line) — reflow.

VERDICT: accept
KANBAN-DONE Y-59
