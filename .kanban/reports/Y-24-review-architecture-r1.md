# Y-24 review — architecture, round 1

Checked: `git diff build...HEAD`, architecture.md "Object tree views"; fmt, clippy -D warnings, tests pass.
Scope: no `Cargo.toml`/`lib.rs` change. Signatures match (`Node::Contents`, `DbObject`, `Event::Contents` re-exported via `db/protocol.rs`). Threading unchanged (DB thread owns client, `Event` over mpsc).

Findings:
- src/db/catalog.rs:394 — `children(&Node::Contents{..})` is callable and would read the 4-column answer as `Item`s (name, schema) with the kind and count silently dropped; only the worker's routing prevents it. Why: a type-level trap in a public fn; low risk today. Optional: `debug_assert!`/doc line, or leave.
- src/db/worker.rs:528-570 — the Contents arm repeats the read / forget_failed_reader / checked-failure sequence of the generic arm. Why: duplication; a shared helper would shrink it. Taste, not a defect.

No gap against scope: one statement, metadata views only, no `dm_`, no `COUNT(`; the tree asks `Databases` and `Contents`, never `Schemas`/`Objects` (explorer and perf_frames panic/err if it does); columns stay lazy.

VERDICT: accept

KANBAN-DONE Y-24
