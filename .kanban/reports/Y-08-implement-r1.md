# Y-08 implement r1

## Changed
- `src/es/index_query.rs` — `console` adds the `highlight` block (fields `*`, `require_field_match: false`,
  fragment 80, 1 fragment, tags `\u0001`/`\u0002`) only when `search` is non-empty. Query clauses unchanged.
- `src/es/reply.rs` — `pub(crate)` `MATCH_START`, `MATCH_END`, `MATCH_TYPE` (`es_highlight`), `MatchLine`,
  `match_lines`. `hits_set` puts a first column `match` (type `es_highlight`) when any hit carries a marked
  fragment: one `field: fragment` line per highlighted field, line breaks/tabs in a fragment flattened,
  `x.keyword` dropped when `x` is highlighted too. Highlights with other tags (user's own) add no column.
- `src/ui/grid.rs` — grid finds the `match` column by type: draws the first line as `field: fragment` with
  matched parts strong on the selection colour (LayoutJob, no markers), hover lists every field; tints
  each cell whose field (or parent of a sub-field) was highlighted with `selection.bg_fill × 0.35`;
  `match` header neither sorts nor filters, its cells offer no Filter/Exclude value; cell copy and every
  TSV copy (row, picked rows, block) strip the markers.
- `tests/live_es.rs` — two live tests.
- No new `pub` items (architecture has no Y-08 interface); no `Cargo.toml` change.

## Tests (acceptance)
- `index_query::tests::only_a_search_text_asks_for_highlights` — highlight block with text, none without.
- `reply::tests::highlights_become_a_match_column_with_marked_ranges` — field + fragment per hit, markers → byte ranges, multi-line flattened.
- `reply::tests::highlights_without_markers_add_no_match_column`.
- live `a_match_in_a_field_without_a_column_is_named` — field in `_source.excludes` (`store: true`): no column, match cell names `secret`.
- live `a_match_after_the_first_line_shows_in_the_fragment` — term on line 2 appears in the match line.
- `grid::tests::matched_cells_are_tinted_and_no_marker_is_drawn` — accent fill behind matched cells (incl. `city.keyword` → `city`), none behind others; no marker in any drawn text or copied cell.

## Verification
- `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (lib 1542 passed, 5 ignored; all other targets ok).
- `ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD=… cargo test --test live_es -- --ignored --test-threads=1` — 17 passed.

## Open
- `Copy as` (JSON/INSERT/…) and file export of a `match` cell still carry the `\u0001`/`\u0002` markers: those paths live in `model/export.rs` / `ui/app`, outside this card's boundary.
- A typed-over index tab (free console) that keeps the generated highlight block also gets the match column; intended.

KANBAN-DONE Y-08
