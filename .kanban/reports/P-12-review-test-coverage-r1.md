# P-12 review — test-coverage, round 1

Checked: `git diff build...HEAD` (b31617e). `cargo fmt --check`, `cargo clippy --all-targets -D warnings` and `cargo test -q` all pass (288 passed).

## Findings

- `src/ui/grid.rs:179` `arrow_move` — no test. **AC3 has no test that would fail if it broke.** Bugs nothing would catch: the up and down steps swapped, missing `.min(rows - 1)`/`.min(cols - 1)` clamps (Down on the last row or Right on the last column moves out of bounds), a key that moves both axes, or modifiers not checked (Shift+Arrow also moving). The repo already tests egui input headlessly (`src/ui/run_gate.rs:431` `raw_input` + `Context::run`). You could also pull the step out into a pure `fn step(current, dr, dc, rows, cols) -> Selection` and test edges and corners there.
- `src/ui/grid.rs:197` `copy_shortcut` — no test. **AC2 has no test that would fail if it broke.** egui's `consume_shortcut` ignores an extra Shift, so a plain Ctrl+C shortcut also matches Ctrl+Shift+C. The code only works because the row shortcut is checked first. Reordering the checks, or dropping the `!row &&` guard, would make Ctrl+Shift+C copy the cell, and no test would notice. The "NULL → empty" rule for a single cell (`unwrap_or_default()`) is untested too: a change to `NULL_TEXT` or `rs.cell(..)` would paste `NULL`. To test it: run a `Context` frame with a `Key::C` event and the Ctrl or Ctrl+Shift modifiers, then assert the `OutputCommand::CopyText` in `platform_output`. Cover the cell, the row and a NULL cell.
- `src/ui/grid.rs:296` `row_tsv_escapes_what_would_move_or_split_a_field` — the escaping half repeats the input (`"x\ty"`, `"p\r\nq\rr\ns"`) and the expectation of `src/model/export.rs:367`. It catches no bug in `row_tsv` that `row_tsv_leaves_null_empty_and_a_missing_row_blank` doesn't already catch: header kept, trailing newline kept, wrong row. Minor: keep one value with a tab to prove that `row_tsv` goes through `export`'s rules (AC4) and drop the rest, or leave it as is.

## Covered

- AC4 `row_tsv`: both tests fail on a kept header, a kept trailing newline, an off-by-one row, NULL written as text, or a panic on a missing row.
- AC1 click and highlight live in `show_grid`, which the brief exempts.

VERDICT: rework
KANBAN-DONE P-12
