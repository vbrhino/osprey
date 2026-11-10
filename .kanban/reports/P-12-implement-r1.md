# P-12 — implement r1

## Changed

| File | What |
|---|---|
| `src/ui/grid.rs` | `Selection { row, col }`; `show_grid(ui, rs, widths, selected) -> Option<Selection>`; `row_tsv(rs, row) -> String`; private `arrow_move` (arrow keys, clamped to the grid) and `copy_shortcut` (Cmd/Ctrl+C cell, Cmd/Ctrl+Shift+C row); two `row_tsv` tests |
| `src/ui/app.rs` | compile fix only: both `show_grid(..)` calls pass `None` |

Behaviour added to `show_grid`:

- table built with `.sense(egui::Sense::click())`; a cell click sets the selection, the selected cell
  is painted with egui's own selection background (`TableRow::set_selected` per cell).
- arrows move the selection while the grid area is hovered, and the move asks the table to
  `scroll_to_row(row, None)`.
- copy uses `ui.ctx().copy_text(..)`: cell text (`NULL` → empty) with `Modifiers::COMMAND`,
  row with `COMMAND | SHIFT` (checked first — `consume_shortcut` matches Shift loosely).
- `row_tsv` calls `export(rs, row..row+1, Format::Tsv, ..)` and drops the header line, so the TSV
  field rules (tab/CR/LF → space, NULL → empty field) are export's, not a second copy of them.
- a caller that passes `None` every frame keeps its selection in egui's temp data under
  `SELECTION_ID`; a caller that passes a selection wins (that is what P-13/P-14 will do).

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All three green: clippy no findings, `288 passed; 0 failed; 3 ignored` (lib), 2 passed (example),
22 ignored (live tests). Committed as `b31617e`.

## Checked by hand, not committed as tests

The brief exempts drawing from tests, so the interaction paths were driven through headless egui
frames (`Context::run_ui` with synthetic pointer/key events) and then removed:

- click on a cell → `Some(Selection { row: 1, col: 0 })` back from `show_grid`.
- arrows move, and a move at the last row/column stays on it. **This caught a real bug**: the first
  version only saturated the low side, so ArrowRight on the last column returned an out-of-bounds
  column, which the next frame then dropped and the selection was lost. Now clamped to `rows`/`cols`.
- Cmd/Ctrl+C copies the cell text, `NULL` → `""`; Cmd/Ctrl+Shift+C copies `x y\tp q` for a row whose
  cells held a tab and line breaks.
- with the pointer moved off the grid, Cmd+C copies nothing (the editor keeps its Ctrl+C: the editor
  is shown before the results and consumes the key first).
- selection survives frames when the caller passes `None`.
- scroll into view: with a 500-row set and a 400×200 window, an arrow move to row 491 scrolls the
  body toward it over the following frames (egui animates the scroll).

## Open

- Column-resize dragging with cells now sensing clicks was not exercised by hand; the resize handles
  are separate `click_and_drag` interactions, so it is expected to be unaffected.
- One arrow move per frame: holding an arrow moves at the key-repeat rate, not one cell per event
  batch. Deliberate.
- `consume_shortcut` matches Shift loosely, so Shift+Arrow also moves the selection. No range
  selection in this card, so it is harmless; a later range feature must match modifiers exactly.
- The grid's hover gate is the area the grid takes (`available_rect_before_wrap`), which for a short
  result set includes the empty panel below it.

KANBAN-DONE P-12
