# R-17 review — architecture, round 1

Checked: diff `build...HEAD` touches only `src/ui/index_tree.rs` (new) and `src/ui/mod.rs` (+`pub mod index_tree;`). Public signatures (`IndexTree`, `IndexTreeAction`, `new/reset/request/apply/show`) match architecture.md. No threading violation: pure UI state, commands are returned, not sent. `cargo fmt --check`, `clippy -D warnings`, `cargo test` pass (7 index_tree tests).

Findings (minor, none a defect):
- src/ui/index_tree.rs:~268 — alias vs index chosen by `item.detail.starts_with("alias")`, coupled to the worker's `"alias → …"` text (es/worker.rs:305) — a wording change there silently shows the table icon; acceptable given `Item` has no kind field, but worth a shared const if touched later.
- src/ui/index_tree.rs:~87 — `Default` impl besides `new()`: small extra, harmless (clippy `new_without_default`).

VERDICT: accept
KANBAN-DONE R-17
