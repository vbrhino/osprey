# Y-07 review: code-guidelines (r1)

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test -q` all pass. No `#[allow]`, no dead code, `Cow` borrows the fitting case.

Findings (minor, none a defect):

- src/ui/grid.rs:~429 — `let fitted = elide_middle(..)` shadows the outer `let mut fitted = None` (the double-click column, assigned later in the same closure) — a different thing under one name; rename the cell one (e.g. `cut`).
- src/ui/grid.rs:~429 — every visible cell, every frame, measures its full text glyph by glyph (up to 256 chars) even when it fits; on a hot path. Cheap guard: skip `elide_middle` when `text.len()` is far under `ui.available_width()`, or measure only on overflow.
- src/ui/index_tree.rs:~332 — `name_and_detail` measures the whole name once for `name_width` and again inside `elide_middle`; reuse the first measurement.
- src/ui/grid.rs:~533 — a double click calls `column_widths` for all columns and keeps only `[col]`; wasteful but one-shot.

VERDICT: accept

KANBAN-DONE Y-07
