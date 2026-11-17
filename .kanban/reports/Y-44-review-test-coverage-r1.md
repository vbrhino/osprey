# Y-44 review r1 — test-coverage

`cargo test -q`: all green (1959 unit + integration; live tests ignored).

## Findings

1. src/ui/grid.rs:~3256 (`a_nested_array_shows_its_count_and_copies_its_json`) — AC "export and copy keep the raw JSON of `lines`": copy is asserted (`row_tsv`), export is not. No `export(Format::…)` call over a set with a `lines` array. The test only proves the set bytes are untouched, which holds by construction. A future export path that reads the display form would not fail it. Add one export assertion (csv or json) over the same set. Minor.
2. src/es/reply.rs `SCORING_CLAUSES` / `the_score_column_follows_the_query_that_scored` — only `match` and `simple_query_string` are covered. 8 of 10 clauses (`multi_match`, `query_string`, `fuzzy`, `function_score`, …) are untested, so a typo or removal passes. The recursive walk is covered only for `match` at depth 2 (`query.match`). Nothing covers a `match` inside `bool.should`/`must` (arrays), the `Value::Array` arm, an unparseable body, or `body: None`. Add a table loop over all clauses plus a nested-in-bool case, a `None` body and a non-JSON body.
3. src/es/reply.rs `scores` — `match` under `bool.filter` makes `_score` appear although that clause does not score. No test pins this either way. The card says "a scoring clause", so decide and pin it in the test.
4. src/ui/grid.rs `array_summary` — singular/plural and name rules are covered only by `2 lines` / `1 line` with a column named `lines`. Untested:
   - a dotted path (`customer.lines` → last segment; the card says "last path segment")
   - a field not ending in `s` (`item` → `2 items`)
   - a singular field name with one item (`item` → `1 item`)
   - a field ending in `s` that is not plural, with one item (`status` → `1 statu`, a defect nothing would catch)
   - a mixed array of objects and scalars (falls to the join branch)
   - an array of arrays
   Add a table-driven test over `array_summary` / `document_summary`.
5. src/ui/grid.rs `document_summary` — `{1 field}` (singular) and `{0 fields}` are untested. A broken singular branch passes. Scalar JSON (a bare `[`-opening non-JSON text, e.g. `[abc`) falling through to the raw text is also untested.
6. src/ui/grid.rs `a_date_column_shows_an_instant_without_its_seconds_or_zone` — the `date` AC says "tooltip the raw value". `hover_raw` and the `Shown::hover` selection are not asserted anywhere (neither for dates nor for summaries). That is the only place the raw value reaches the user. Also untested: fractional seconds (`…08:30:00.123Z`), a numeric offset (`…+02:00`, which is silently dropped, so the shown time is not UTC), and malformed near-misses that `instant_like` must reject (`2026-01-15T08:3x`, a 15-byte string, a non-ASCII char in the first 16 bytes). Without them, loosening `instant_like` (which guards the `&text[..10]` byte slice) breaks nothing. Pure helpers `instant_like`/`instant_text` merit direct tests. A `date` text with a multi-byte char inside the first 16 bytes is a panic risk, and no test shows `instant_like` rejects it. Verify it does and pin it.
7. src/ui/grid.rs `a_date_column_shows_an_instant_…` — covers only a `date`-typed column. No test that a `keyword` column holding `2026-01-15T08:30:00Z` stays raw. That is the `ty == ColumnType::Date` guard, the cheapest regression to introduce.
8. src/ui/app/view.rs `weak_column` — new branch (index tab → position of `_id`) is untested. `index_tabs.rs` asserts only texts, not that `_id` is drawn weak or at the far right. Grid-level `a_nested_array…` hand-passes `weak: Some(1)`, so a wrong `weak_column` (e.g. no match → None, or a key-tab regression because of the reordered `if`) passes. Add an app-level test: the colour of the `_id` text equals the row-number colour on an index tab, and `weak_column` returns None for an index set without `_id`.
9. src/ui/app/tests/index_tabs.rs `an_index_tab_shows_a_nested_array_as_what_it_holds` — good for the `documents` flag from `tab.index()`. Missing the converse: a non-index tab (SQL tab with a JSON varchar) must stay raw through `show_results`. Only the grid-level `documents: false` test covers it, not the wiring in view.rs, where `documents` is computed twice (`column_widths` call and `GridView`). A divergence between the two (width sampled on summaries, drawn raw) is untested through the app.
10. src/ui/grid.rs `an_array_of_scalars_and_an_object_show_what_they_hold` — covers only the over-60 cut with all strings. Not covered: a short list (`a, b, c`, no `…`, the form in the card), numbers/bools/null items (`other.to_string()` branch), a multi-byte char at the cut boundary (`cut_at` slices bytes by `char_indices`, so it is safe, but unpinned), an exactly-60-char list (off-by-one on `>=`). The asserted `SUMMARY_CHARS + 1` length is consistent with the cut at 60 plus `…`.
11. src/es/reply.rs `index_count` — only 1 vs 2 distinct indexes. Hits with no `_index` field, or one index repeated across 1000 hits, are untested (the latter is the alias case, which only the ignored live test exercises).
12. src/es/reply.rs `hits_set` — `match` column plus `_index` plus `_score` ordering is untested together (match first, then `_index`, `_score`, fields, `_id` last). A mutation putting `_id` before fields in the marks branch is caught only for the no-marks case. Low value; add one combined assert.
13. tests/uat/es.rs — `!uat.sees_exactly("_index")` passes vacuously if the grid draws the header differently (e.g. truncated or not rendered). There is no positive control that `_id` is shown and last. Add `assert!(uat.sees_exactly("_id"))` in the same test.
14. Live ACs (match_all, `paid` search, `shop-orders*` alias) are covered by `tests/live_es.rs`, which is `#[ignore]`. Fine for the card, but the live test does not assert the `lines` cell in the grid as `N lines`, only the raw `[` in the set. The AC "lines as `2 lines` style text" is covered at the app level (index_tabs) and in the UAT.

## Redundant or weak tests

- `hits_set_is_kept_unless_empty_beside_aggregations`: `columns().len() == 1` restates the implementation (only `_id`). It catches a regression only by accident. Assert the column name instead.
- `a_document_column_is_as_wide_as_its_summary`: the `45.0` literal for the raw JSON length is a magic number tied to the fixture string. It catches the bug, but a computed `raw.chars().count()` would be clearer. Not a defect.

VERDICT: rework

KANBAN-DONE Y-44
