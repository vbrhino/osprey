# R-22 review — code-guidelines, round 2

Checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` clean; `cargo test -q` 912 passed, 0 failed. No `#[allow]` in the diff.

Round-1 findings:

- `show_children` assigned out of a match arm — fixed: `let ready = match … { … => Some(take(items)), … => { …; None } }`.
- `Vec<&Item>` / `Vec<&TableRef>` per frame — fixed: `picked` returns `(count, Option<Vec<usize>>)`; no indices and no pass when the filter is empty, `row_at` indexes the slice directly.
- `tree_row_height(ui)` computed for unused arms — fixed: called only in the `Objects` and `Columns` arms.

New code (`open` set, `spans`, `show_rows`, `row_at`, `picked`): borrows throughout, no clones on the per-frame path, `spans` allocates only when a table is open. No new defect.

VERDICT: accept

KANBAN-DONE R-22
