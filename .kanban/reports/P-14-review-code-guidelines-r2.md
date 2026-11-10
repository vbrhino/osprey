# P-14 review — code-guidelines, round 2

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` pass (526 passed).

Round-1 findings:

- `flat` per-frame allocation — fixed: src/ui/app/view.rs:212-218 builds it only when `widths[index]` is empty.
- `copy_set` lossy copy — fixed: src/ui/app/export.rs:238 `text_of` uses `String::from_utf8`, lossy only on `Err`.
- `show_cell_viewer` column-name clone — fixed: src/ui/app/export.rs:182 borrows `&set.columns()[..].name`; reset moved after the panel.
- `copy_set` early-return shape — fixed: `let Some(set) = .. else { return }` + `rows > COPY_MAX_ROWS` guard (export.rs:141-151).

No new defects from the fixes.

VERDICT: accept

KANBAN-DONE P-14
