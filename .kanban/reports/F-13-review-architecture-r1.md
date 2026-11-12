# F-13 review: architecture (r1)

Checks: `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` clean. The `aggregate` test filter matched 0 tests, so I did not confirm that the new tests run.

Findings:
- src/ui/app/aggregate.rs:80 — each block change clones the whole `ResultSet` and spawns a thread, and a superseded thread is never cancelled. Holding Shift+arrow on a 1M-cell set therefore queues one full clone plus a full scan per keystroke. The off-UI-thread requirement still holds, and sort and export clone the same way (architecture.md:56, :791). Minor; a generation or cancel flag, or a debounce, would fix it. Not a rework item.
- .kanban/architecture.md assigns F-13 no files and no signatures. The card adds `model/aggregate.rs`, `ui/app/aggregate.rs` and the `GridView::extent` / `GridAction::Extend` surface in `grid.rs`. The layout fits the existing export/sort pattern: a short-lived thread, a `std::sync::mpsc` channel, no shared state, and the DB thread untouched. `lib.rs`, `Cargo.toml` and the other modules are unchanged. The only other edit is the `pub(super)` visibility change in `tests/sort.rs`.
- No over-engineering found: two small structs, one function, and no traits or generics.

VERDICT: accept
KANBAN-DONE F-13
