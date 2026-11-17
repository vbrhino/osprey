# Y-44 implement r2 — rework of the r1 review

Branch state: r1 commits `89701f7`…`e6d795c` plus r2 commits `d3dcdf7`, `d7a49e0`, `3eb2668`, `ea93080`.
Nothing pushed. Worktree clean.

## What changed

| File | Change |
| --- | --- |
| `src/es/reply.rs` | `scores` walks only the request's `query`, skips `filter` / `must_not` / `post_filter` / `aggs` / `aggregations` / `highlight`, and counts a clause only when its body is an object (a document field named `match` is no clause). `index_count` → `spans_indexes`: stops at the first differing `_index`, no allocation. |
| `src/ui/grid.rs` | `singular` / `plural` helpers replace the blind `strip_suffix('s')`: `lines`→`1 line`, `item`→`2 items`, `status`→`1 status` / `2 statuses`, `address`→`1 address`, `city`→`2 cities`, `cities`→`1 city`, `box`→`2 boxes`. `instant_like` now checks what follows the minute (nothing, a zone, or seconds that a fraction/zone may follow), so `2026-01-15T08:300Z` and a 15-byte or multi-byte near-miss are drawn raw. `column_types(rs, formats)` returns an empty Vec when no format rebuilds a cell and no column can hold an instant (`holds_instant`, four ASCII bytes). `use serde_json::Value` for the repeated path. |
| `src/ui/app/view.rs` | `weak_column` matches on `tab.source` (`Key` → key view, `Index` → position of `_id`, else None); no `.then(…).flatten()`. |
| `src/es/index_query.rs` (tests) | `the_console_shows_the_columns_of_the_request_it_runs`: the console body browsed / searched / chip-filtered answers with `[…,_id]`, `[match,_score,…,_id]`, `[…,_id]`. |
| `src/es/reply.rs` (tests) | `the_score_column_follows_the_query_that_scored`: loop over all 10 `SCORING_CLAUSES`, `bool.must`/`bool.should`/`function_score` nesting, and the negatives `match_all`, `bool.filter` `match`, `bool.must_not` `match`, `match` inside `aggs`, `{"term":{"match":…}}`, non-JSON body, `body: None`. `the_index_column_appears_only_when_the_hits_span_indexes`: no `_index` anywhere, one index repeated, two indexes with one hit naming neither. `a_search_with_marks_two_indexes_and_a_score_orders_its_columns`: `match`, `_index`, `_score`, fields, `_id`. Empty-hits test asserts the column name instead of `columns().len()`. |
| `src/ui/grid.rs` (tests) | `a_document_summary_names_its_field_and_counts_what_it_holds` (17 rows: dotted path, `item`/`items`, `status`, `address`, `city`/`cities`, `box`, mixed array, array of arrays, `{1 field}`, `{0 fields}`, `[abc`, plain text). `an_array_of_scalars_shows_its_values_cut_at_sixty` (short list, numbers/bools/null, exactly-fitting list, cut with `…`, multi-byte at the cut). `a_nested_array_shows_its_count_and_copies_its_json`: `export(Format::Json)` carries the document and never the summary; a real hover shows the raw JSON. `a_date_column_shows_an_instant_without_its_seconds_or_zone`: fraction, `+01:00`, `date_nanos`, `keyword` column stays raw, near-misses, hover shows the whole instant. |
| `src/ui/app/tests/index_tabs.rs` | index tab: `2 lines` is drawn in the weak colour, and the row number and the hit's id are weak alike (two weak `1`s). |
| `tests/live_es.rs` | `hits_from_two_indexes_show_the_index_each_came_from`: two scratch indexes searched as `a,b` → `_index` first, `_id` last, both names in the cells. |
| `tests/uat/es.rs` | chip-only search: no `_score`, no `_index`; box search on `shop-customers`: `_score` is a column. |

## Review findings

- architecture 1 (`scores` over-reports): fixed, pinned by the filter/must_not/aggs/field-name cases and by the console test.
- architecture 2 (pluralisation): fixed with `singular`/`plural`, pinned by the table test.
- architecture 3 (doc drift): not edited — `.kanban/architecture.md` is outside the card's boundaries, and its `column_widths` / `GridView` blocks already predate `Forms`, `links` and `weak` from earlier cards. See open points.
- architecture 4 (`_index`/`_score` apply to every `shape` caller): kept deliberately. A console tab running `GET /x/_search` with a `match_all` scores nothing and spans one index, so the column would say nothing there either. Now pinned by `the_console_shows_the_columns_of_the_request_it_runs`.
- code-guidelines: `index_count` allocation, `column_types` per-frame work, repeated `serde_json::Value`, `weak_column` pattern and the stray `format!` comma are all addressed; `scores` as above.
- test-coverage 1–8, 10–13: addressed as in the table. 9 (app-level converse: a non-index tab keeps raw JSON through `show_results`) and the `weak_column`-returns-None case are not covered — see open points.

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```
exit 0: 1962 lib tests, plus example/integration suites, 0 failed, no warnings. The release-only sort perf test is not run by this debug command and was not touched.

Live suites:

```
MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' \
REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' \
ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!' \
cargo test --test live --test live_redis --test live_es --test uat -- --ignored --test-threads=1
```
`live` 108 passed, `live_es` 22 passed, `live_redis` 51 passed, `uat` 14 passed, 0 failed.

## Open points

- `.kanban/architecture.md` still shows `column_widths` without the `documents` parameter and `GridView` without its `documents` field (and without `Forms`/`links`/`weak` from earlier cards). The overseer should fold those contract blocks; the card's boundaries did not include the board file.
- Summaries are scoped to index tabs (`documents: tab.index().is_some()`). A free console tab that runs `GET /x/_search` by hand still draws raw JSON cells; its meta columns are suppressed.
- A `date` cell with a non-UTC offset loses its zone suffix in the drawn minute; the raw value stays in the set, in copy/export and in the hover.
- `plural` is English heuristics, not a dictionary: `data` → `2 datas` would be wrong, and Dutch field names (`regel` → `2 regelen` is right by accident, `adres` → `2 adres`) are as good as the rule. The count in front carries the meaning.
- Not covered by tests: an app-level check that a non-index tab keeps JSON cells raw through `show_results` (only the grid-level `documents: false` test), and `weak_column` returning None for an index set without `_id`. A divergence between the two `documents` call sites in `view.rs` would show as a mis-sized column, not a wrong cell.
- Document pane (Y-45) untouched; the value pane still shows raw JSON.

KANBAN-DONE Y-44
