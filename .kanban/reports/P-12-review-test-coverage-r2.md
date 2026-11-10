# P-12 review — test-coverage, round 2

Checked: `git diff b31617e..HEAD` (a6c6759). `cargo fmt --check`, `cargo clippy --all-targets -D warnings` and `cargo test -q` all pass (290 passed).

## Round-1 findings

- `arrow_move` without tests — **fixed.** `arrow_keys_move_the_selection_within_the_grid` drives real key events through `show_grid`. Swapped Up/Down (Down from the first cell stays put) fails it, and so do swapped Left/Right (Left from the first cell moves) and a missing clamp on either axis (the out-of-range selection is filtered to `None`). Shift+Arrow is not covered. That example was illustrative and doesn't block.
- `copy_shortcut` without tests — **fixed.**
  - `copy_the_cell_answers_the_copy_event_and_leaves_null_empty` covers the cell copy and NULL → empty.
  - `copy_the_row_wins_over_copy_the_cell` covers Ctrl+Shift+C → row TSV with export escaping.
  - The inputs match the real backend: egui-winit 0.37 `is_copy_command` uses `command_only()`, so Ctrl+C arrives as `Event::Copy` and Ctrl+Shift+C as a `Key::C` event.
  - Dropping the row path, or copying the cell text instead of the row, fails the row test.
- Duplicate escaping test in `row_tsv` — **fixed.** The two tests are merged into `row_tsv_is_the_rows_line_of_the_tsv_export`, with one tab value to tie it to the export rules.

## New code in the fix

- `src/ui/grid.rs:209` — the `!ui.ctx().text_edit_focused()` guard (a focused editor keeps Ctrl+C) has no test. Removing it would make the grid overwrite the editor's copy unnoticed. This is a new gap, not a defect in what is tested, so it doesn't block. A test needs a frame with a focused `TextEdit` plus `Event::Copy` and must assert the grid copies nothing.
- `scroll_to_rect` for the moved column and `if selected.is_none()` around the stored selection both sit in `show_grid` drawing code, which the brief exempts.

VERDICT: accept
KANBAN-DONE P-12
