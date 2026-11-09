# M-09 — implement r1

## Changed
- `src/ui/grid.rs` — implemented `column_widths` and `show_grid` (only file touched; commit `309bb2e`).

`column_widths`: per column, max of header chars and cell chars over `0..row_count().min(sample_rows)`;
NULL counts `NULL_TEXT.chars().count()` (4); width `(chars as f32 * char_width).clamp(min, max)`.
Private consts: `NULL_TEXT = "NULL"` (same text the grid renders), `MIN_COLUMN_WIDTH = 32.0`,
`ROW_NUMBER_WIDTH = 48.0`.

`show_grid`: `egui::ScrollArea::horizontal().show(ui, ..)` around `TableBuilder::new(ui).striped(true)
.resizable(true)`, first `Column::initial(48.0).at_least(32.0)` for row numbers, then per width
`Column::initial(w).at_least(32.0).clip(true)`. Header: `#` then `ui.strong(&column.name)`.
Body: `body.rows(row_height, rs.row_count(), |mut row| ..)` with
`row_height = ui.text_style_height(&TextStyle::Body)`; cell `Some(t)` → `ui.add(Label::new(t).truncate())`,
`None` → `ui.weak(NULL_TEXT)`. No `format!` per cell — only the row number allocates.

## Tests (5, one per plausible bug)
`width_follows_the_longer_of_header_and_cell`, `width_counts_characters_not_bytes`,
`null_counts_as_four_characters`, `only_the_first_sample_rows_are_measured`,
`width_is_clamped_to_the_range`.

## Verification
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
Green, chain exit 0: clippy no warnings, `20 passed; 0 failed; 1 ignored` (5 new grid tests).

## Virtualization evidence (scratch test, not committed)
Temporarily appended a scratch test: 1 000 000 rows × 10 columns (with NULLs), one headless
`egui::Context::run_ui` frame at 1200×800 through `column_widths` + `show_grid`:
`shapes 743, elapsed 26.0 ms, rows 1000000` — only the visible rows are laid out, no panic,
no `log_or_panic` about extra columns. Removed before the commit; the file was restored from a copy
and re-verified. (The scratch run itself aborted on an unrelated epaint panic: `TexturesDelta with 1
unapplied deltas` — the headless harness drops the font texture, not grid code.)

## Open / decisions for the reviewer
- Row numbers are displayed 1-based (`row.index() + 1`); the brief fixed `row.index()` as the source, not the display.
- Row-number column width is a fixed 48 pt (`Column::initial`), not `Column::auto()` — auto-sizing a virtualized
  column measures only visible rows, which makes the column jitter while scrolling.
- `clamp(min, max)` panics if a caller passes `min > max`; no guard added (caller contract, M-13 passes constants).
- `show_grid` asserts `widths.len() == rs.columns().len()` with a `debug_assert_eq!` (same style as
  `ResultSet::append`); in release a mismatch would index past `widths`.

KANBAN-DONE M-09
