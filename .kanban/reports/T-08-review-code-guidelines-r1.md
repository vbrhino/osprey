# T-08 review: code-guidelines (r1)

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all clean. No `#[allow]` added.

Findings (minor, not defects):
- src/ui/grid.rs:`show_grid` — `column_lefts` allocates a `Vec<f32>` (cols+1) and `header_rects` a `Vec` every frame; small next to layout cost, but a hot path. Acceptable at 200 columns.
- src/ui/grid.rs:`resize_handle` — takes 5 args; fine, no action.

No borrow/clone misuse, no dead code, `match` used where fitting, header label no longer clones the column name.

VERDICT: accept
KANBAN-DONE T-08
