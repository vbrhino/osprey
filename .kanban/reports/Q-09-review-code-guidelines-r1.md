# Q-09 review: code-guidelines, round 1

Checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all clean. No `#[allow]`, no dead code. The brief refers to a Standards section that it does not contain; judged on idiomatic Rust only.

Findings (all minor, none blocking):

- src/ui/app/view.rs:364-374 — `GridView { order: None, sorted: None, filterable: false }` spells out `GridView::default()` — use `&GridView::default()`, so a new field does not need touching here.
- src/ui/grid.rs:119 — `ui.style_mut().interaction.selectable_labels = false` changes the style of the caller's `ui`, so it leaks to everything drawn after the grid in that `ui` — wrap the grid body in `ui.scope(..)` or restore the value.
- src/ui/grid.rs:276-284 vs src/model/export.rs:82-88 — the clamp `order.len().min(rs.row_count())` and the `order.map_or(row, |o| o[row] as usize)` mapping exist twice (`display_rows`/`source_row` in grid, inline in `source_rows` in export) — one `pub(crate)` helper in the model would keep the two in step.

VERDICT: accept

KANBAN-DONE Q-09
