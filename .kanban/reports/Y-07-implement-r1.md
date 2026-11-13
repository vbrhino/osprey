# Y-07 implement r1

## Changed
- `src/ui/text_fit.rs` (new, registered in `src/ui/mod.rs`): `pub fn elide_middle(text, max_width, measure) -> Cow<str>` (bisect on kept chars, tail >= head, char-safe, ellipsis alone below its width); `pub(crate) fn text_width` (per-glyph sum). Tests: fit/multibyte/tail>=head, width below ellipsis.
- `src/ui/index_tree.rs`: `name_and_detail` gives the name its measured width (+2 pt slack), elides it in the middle, detail takes the rest and is truncated first (skipped when no room). `NAME_SHARE` removed. Hover keeps the full name. Test: two names sharing 38 chars differ in a 200 px tree.
- `src/ui/grid.rs`: cell text elided to the column width, hover shows the (display_text-capped) value on every cell. `resize_handle` now `click_and_drag`, returns `(delta, double_clicked)`; a double click fits the column via `column_widths` (same measure, 200 sampled rows, `[MIN_COLUMN_WIDTH, window room]`) and marks the grid dragged. Test: double-click header edge widens the column and shows the full value. Existing `a_long_cell_is_cut...` test adjusted (cell is now also elided to width).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — all green (1538 lib tests pass).

## Open
- Grid hover tooltip appears on every non-NULL cell, not only elided ones (literal reading of the brief).
- Elision measures per glyph without kerning; 2 pt slack in the tree, grid relies on `.truncate()` as backstop.

KANBAN-DONE Y-07
