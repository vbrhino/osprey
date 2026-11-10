# Q-09 review — architecture (round 1)

Checks: `cargo fmt --check`, `clippy --all-targets -D warnings`, `cargo test -q` all pass (655 passed).
Diff touches only `src/ui/grid.rs`, `src/model/export.rs` and the forced compile fixes in `src/ui/app/{export,view}.rs`. No Cargo.toml, lib.rs or mod.rs change.

Signatures: `GridView`, `GridAction`, `show_grid(..., view) -> (Option<Selection>, Option<GridAction>)` and `export(rs, rows, order, format, table, out)` match architecture.md. Threading rules untouched.

Findings:

- src/ui/grid.rs:~120 — `ui.style_mut().interaction.selectable_labels = false;` in `show_grid` — duplicates the line already in `App::show_slot` (view.rs:354, unchanged from `build`). It also mutates the caller's `Ui` style for the rest of that Ui, a side effect outside the card's scope. Wrap in `ui.scope`, or drop it and leave it to the caller. Minor.
- src/ui/grid.rs:`source_row` / src/model/export.rs:`source_rows` — `order.len().min(row_count)` clamps the display length, but `order[row] as usize` is not clamped. A value >= `row_count` panics in `ResultSet::cell` (index out of bounds). The clamp implies defensiveness the mapping does not have. The order is documented as a permutation, so this is acceptable; a one-line doc note or `debug_assert` would settle it. Minor.
- src/ui/grid.rs:`display_rows` and src/model/export.rs:`source_rows` — the same `order.len().min(row_count)` rule is written twice. Small duplication; acceptable. Leave it unless a third caller appears (Q-24/Q-25).

No gaps against the acceptance criteria. Over-engineering: none (two plain types, no traits or generics beyond `impl Iterator` in private export writers).

VERDICT: accept
KANBAN-DONE Q-09
