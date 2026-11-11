# Q-16 review — architecture (r1)

Scope check: diff is `src/ui/conn_tree.rs` (new) + one `pub mod conn_tree;` line in `src/ui/mod.rs`. No other module, `Cargo.toml` or `lib.rs` touched. fmt, clippy `-D warnings` and `cargo test` pass (763 passed).

Findings:

- src/ui/conn_tree.rs:84-90 — `show_tree` params differ from the architecture.md sketch (`filter: &str`, `favorites_of`, `/* exact params in Q-16's brief */`): it takes `filter: &mut String` and `current_db: impl Fn(i64) -> Option<String>`, and reads favorites from each `Link`. The sketch is explicitly a placeholder and the card owns the exact params, so this is acceptable. Q-17 must call it with a `&mut String` filter kept in the app. Not a defect.
- src/ui/conn_tree.rs:258-272 — `named`/`starts_with` hand-roll a case-insensitive substring match via `char_indices` plus a per-char lowercase iterator. `name.to_lowercase().contains(&filter.to_lowercase())` does the same in one line. Simplicity only, not a defect.
- src/ui/conn_tree.rs:41-43,171 — object tree drawn in a fixed 240 px `allocate_ui`. If `Explorer::show` scrolls internally, this nests scroll areas and clips tall trees. Layout taste; Q-17 can adjust when it is wired in.
- src/ui/conn_tree.rs:71-77 — `TreeAction::OpenKey` is never produced here. It is part of the fixed public enum (Q-22 produces it), so keep it.
- No threading concerns: the panel only reads `Link`, builds actions and never blocks or touches channels. The grouping/filter is the pure `listed` over the existing `grouped`, and it is tested.

VERDICT: accept

KANBAN-DONE Q-16
