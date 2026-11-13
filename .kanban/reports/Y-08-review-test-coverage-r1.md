# Y-08 review — test-coverage r1

Scope: `git diff build...HEAD` (12f9898). Ran `cargo test -q --lib -- highlight match_`: 12 passed.

## AC → test

| AC | Test | Fails if broken |
|---|---|---|
| highlight block with text, none without | `index_query::tests::only_a_search_text_asks_for_highlights` | yes: exact block (tags, sizes, `require_field_match`) and absence both asserted |
| field + fragment per hit, markers → ranges | `reply::tests::highlights_become_a_match_column_with_marked_ranges`, `highlights_without_markers_add_no_match_column` | yes: column position/type, empty cell for hit without highlight, `x.keyword` drop, `\n` flattening, two ranges per line, foreign tags → no column |
| live: match only in a field without a column | `live_es::a_match_in_a_field_without_a_column_is_named` | yes: `_source.excludes` + `store: true` makes `secret` columnless; match line names it |
| live: term after the first line | `live_es::a_match_after_the_first_line_shows_in_the_fragment` | yes: value is under 80 chars, so without flattening the first line would lack `zebra` |
| kittest: accent tint, no markers | `grid::tests::matched_cells_are_tinted_and_no_marker_is_drawn` | yes: tint on the matched cell, sub-field → parent column, no tint on others, no marker in drawn text or single-cell copy |

## Findings (minor, non-blocking)

- `src/ui/grid.rs:739` — `tsv_lines` → `without_markers` (row, picked-rows and block copy) has no test; drop it and every test stays green. Markers would leak into the clipboard. Fix: add a `match` cell to an existing row/block copy test, or copy the row in the Y-08 kittest.
- `src/ui/grid.rs:382` and `:481` — the guards for "match header does not sort" and "match cell offers no Filter/Exclude" have no test. Sorting or filtering on `match` would send a bogus `match` field to ES. These are not ACs, but they are behaviour the card added.

Everything else is fine: each test targets a distinct bug, none restates the implementation, and no private helper is tested in isolation in place of behaviour.

VERDICT: accept
KANBAN-DONE Y-08
