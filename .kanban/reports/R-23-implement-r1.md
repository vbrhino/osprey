# R-23 implement r1

## Changed (`src/ui/grid.rs` only)
- `display_text`: first line, ≤256 chars (`DISPLAY_CHARS`), `…` when cut; the line-break search only scans the first 256 chars (a full scan of a 1 MB cell doubled the frame).
- Body and header cells outside the clip rect (`!ui.is_rect_visible(ui.max_rect())`) call `ui.allocate_space` instead of drawing; width is kept, resized widths stay correct.
- Tests: `a_long_cell_is_cut_for_display_and_whole_for_copy` (cut + copy + row export keep full value), `columns_outside_the_view_draw_no_text`.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (904 passed).

## Perf (release, p95 ms; machine under load avg 5–9 during later runs)
| scenario | baseline (this machine) | after | budget |
|---|---|---|---|
| grid_big_cells | 29.0 | 0.3 | 16 — met |
| grid_wide_scroll | 30.8 | 9.5–12.7 (quiet runs 9.5–11; 13–15 under load) | 8 — NOT met |

## Open
- `grid_wide_scroll` still > 8 ms. Floor: with every cell's content removed it still measures median 8.3 / p95 ~10 ms. The cost is `egui_extras` per cell (child Ui, response, stripe rect) for all 201 columns × visible rows, which `row.col` cannot skip.
- Only fix found: fewer table columns (leading spacer + visible columns + trailing spacer). `TableState::load` drops stored widths when the column count changes, so user column resizing would reset on horizontal scroll. Needs a decision (own resize state, or bypass TableBuilder) — beyond a grid.rs-only change.
- Tried striping painted by hand in visible cells (no gain), reverted.

KANBAN-BLOCKED R-23: grid_wide_scroll p95 ≤ 8 ms not reachable with TableBuilder column virtualization alone (see Open)
