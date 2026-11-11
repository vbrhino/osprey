# R-22 — review architecture r2

Scope: `git diff build...HEAD` still touches only `src/ui/explorer.rs`. `cargo fmt --check`, `clippy -D warnings` clean; `cargo test -q`: 912 passed, 0 failed (+ integration 2/6/10).

## r1 findings

- Per-frame `Vec<&Item>` collect while no filter — fixed. `Explorer::picked` returns `None` indices when the filter is empty; `row_at` indexes the slice directly. No allocation or pass without a filter.
- Equal-row-height limit in `show_rows` — fixed. `spans` carries the line count of open rows, so `above`/`below` account for them; `None` means one line per row. Tests for the windowed paths were added.
- `mem::take` panic exposure — no action (as r1).

## New defects from the fix

- None. `picked`, `row_at` and the `spans` parameter are small private helpers; no new types, traits or public signatures; threading untouched.
- Non-blocking: the `below` loop in `show_rows` sums the remaining spans per frame (cheap arithmetic; for `spans == None` it is `(rows - next) * row_height`). Not worth a rework.

VERDICT: accept

KANBAN-DONE R-22
