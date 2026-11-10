# P-12 — implement r2

Rework of the r1 findings. One commit on the branch: `a6c6759` (r1 was `b31617e`).
Only `src/ui/grid.rs` changed this round; `src/ui/app.rs` keeps the r1 compile fix.

## Findings → fix

| Finding | Fix |
|---|---|
| architecture: plain Ctrl/Cmd+C never fires — egui-winit's `clipboard_shortcuts` turns `command_only()+C` into `Event::Copy` and sends no key (`egui-winit-0.37.0/src/lib.rs:1131`, `is_copy_command:1544`) | `copy_shortcut` now answers `egui::Event::Copy` through a new `take_copy(input)`: it detects the event and removes it from `input.events` (same way egui's own `count_and_consume_key` consumes), so the rest of the ui cannot copy as well. `COMMAND+SHIFT+C` stays a key shortcut. Verified against the vendored source, not memory. |
| architecture: fallback selection shared by every result set, and a caller's `Some` comes back on a later `None` | nothing is stored when the caller passes `Some` — the caller owns the selection; the egui-state copy is only the fallback for a caller that passes `None`. The doc on `show_grid` now states the sharing explicitly (same `Ui`, so a new query or another result set keeps a selection that still fits). Salted per result set is not reachable from inside `grid.rs` while `app.rs` may only pass `None`; P-13/P-14 pass `Some` and own it. |
| architecture: Left/Right does not scroll the column into view | the rect of the cell the keyboard moved to is captured while drawing and, after the table is built, `ui.scroll_to_rect(rect, None)` is called on the inner ui of the horizontal `ScrollArea` — its `end` applies the x axis (`scroll_to_row` still handles y). Only on a keyboard move, so a hand-scrolled grid is not pulled back. |
| test-coverage: AC3 (arrow keys) untested | `arrow_keys_move_the_selection_within_the_grid` drives `show_grid` through `Context::run_ui` frames (house pattern from `run_gate.rs`) and asserts down/up/left/right, including both clamps at the last row and column. |
| test-coverage: AC2 (copy) untested | `copy_the_cell_answers_the_copy_event_and_leaves_null_empty` (cell text, `NULL` → empty) and `copy_the_row_wins_over_copy_the_cell` (row as TSV, tab escaped by export's rules). Both assert the `OutputCommand::CopyText` in `platform_output`. |
| test-coverage: the two `row_tsv` tests overlap | merged into `row_tsv_is_the_rows_line_of_the_tsv_export`: one tab value (proves export's rules are used), NULL as an empty field, a missing row empty, no header, no trailing newline. |

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All three green: clippy no findings, `290 passed; 0 failed; 3 ignored` (lib), 2 passed (example),
22 ignored (live tests). Grid module: 10 tests.

## Mutation-checked

Each of these makes a new test fail, then was reverted: no `Event::Copy` handling; `ArrowUp`/`ArrowDown`
steps swapped; missing row clamp; missing column clamp; `row_tsv` keeping the header line; the cell copy
writing `NULL_TEXT` instead of the cell.

## Checked by hand, not committed as tests

- Horizontal scroll into view: 12 columns × 60 pt on a 400 pt wide screen, nine ArrowRight presses from
  column 0; the selected cell's rect walks from x 637 back to x 204 and settles inside the viewport
  (egui animates the scroll over ~4 frames).
- The r1 checks still hold (click selects, arrows clamp, copy paths, hover gate, persistence).

## Open

- Copy guard: the grid takes `Event::Copy` only when no text edit has keyboard focus
  (`ctx.text_edit_focused()`), otherwise an editor selection copied while the mouse happens to rest on
  the grid would be overwritten by the cell. This is one guard beyond the "grid hovered" wording of the
  acceptance criterion; say the word and I'll drop it.
- The shared fallback id stays: with `app.rs` passing `None`, "Result 1" → "Result 2" keeps a selection
  that is still in bounds. Documented; fixed by the caller passing `Some` (P-13/P-14).
- Column-resize dragging with cells sensing clicks is still unexercised by hand.
- One arrow move per frame (key repeat drives the movement); `consume_shortcut` matches Shift loosely,
  so Shift+Arrow also moves — harmless until range selection arrives.

KANBAN-DONE P-12
