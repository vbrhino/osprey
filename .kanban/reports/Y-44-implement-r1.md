# Y-44 — implement report (round 1)

## What changed

**`src/es/reply.rs`** — the hits set keeps only the meta columns that say something.
- `pub const ID_COLUMN: &str = "_id"`, now the **last** column of a hits set.
- `_index` only when the hits carry more than one distinct `_index` (an alias over one index answers with one → no column).
- `_score` only when the request body names a scoring clause (`SCORING_CLAUSES`: `match`, `match_phrase(_prefix)`, `match_bool_prefix`, `multi_match`, `query_string`, `simple_query_string`, `fuzzy`, `function_score`, `script_score`) — walked over the parsed body, so `match_all` and filter-only queries do not count.
- `shape` → `shape_body(body, marks, scoring)` → `object_sets` → `hits_set(hits, marks, scoring)`.

**`src/ui/grid.rs`** — display transform only; the set keeps raw values.
- `GridView::documents: bool` (new): the columns hold fields of JSON documents.
- `dress()` replaces `shown_text()`: returns the text to draw plus `hover_raw` (hover shows the cell's own text) and `weak` (drawn as the row numbers are). `Forms::of` returns a `Shown { text, moment, hover, weak }`; `Form` carries `hover_raw`/`weak`; `build()` builds it once per cell as before.
- `document_summary` / `array_summary` / `cut_at`: array of objects → `N <last path segment>` (singular for one: `1 line`, `2 lines`, no doubled `s`), any other array → items joined with `, ` cut at `SUMMARY_CHARS` = 60 chars with `…`, object → `{N fields}`. All drawn weak, hover shows the raw JSON.
- `instant_text` / `instant_like`: a `date` column cell written `YYYY-MM-DDTHH:MM…` draws `YYYY-MM-DD HH:MM` (seconds, fraction and zone dropped, tooltip the raw value); a `date` field holding a plain day or free text is drawn as it came. Independent of the picked `DateFormat` — the day part still goes through it.
- `needs_form` also fires for an instant and for a document cell; `column_types(rs)` no longer skips the canonical formats (a `date` column is now read even without a picked format).
- `column_widths(…, formats, documents)` measures the summary, not the JSON behind it.
- test harness: `Drawn.colored` + `Drawn::color(text)` to assert weak drawing.

**`src/ui/app/view.rs`** — wires the index tab: `documents: tab.index().is_some()` (also for the width sample) and `weak_column(tab, set)` = the Redis list-index column, else the hit's `_id` column.

**`examples/perf_frames.rs`** — `column_widths` call sites take the new `documents` argument.

## Tests

- `src/es/reply.rs`: existing hit tests updated for the new column order; new `the_index_column_appears_only_when_the_hits_span_indexes`, `the_score_column_follows_the_query_that_scored`.
- `src/ui/grid.rs`: `a_nested_array_shows_its_count_and_copies_its_json` (count, singular, weak id, raw `row_tsv`), `an_array_of_scalars_and_an_object_show_what_they_hold` (join + 60-char cut + `{3 fields}`), `a_date_column_shows_an_instant_without_its_seconds_or_zone`, `a_grid_without_documents_keeps_its_json_cells_as_json`, `a_document_column_is_as_wide_as_its_summary`.
- `src/ui/app/tests/index_tabs.rs`: `hits()` gained a nested `lines` column; `an_index_tab_shows_a_nested_array_as_what_it_holds` (the app wires `documents`).
- `tests/live_es.rs`: `browsing_the_fixture_index_shows_the_document_fields` (fixture `shop-orders-2026`: no `_index`/`_score`, `_id` last, `lines` cell holds raw JSON), `searching_the_fixture_index_shows_the_score_and_keeps_the_index_out` (`paid` → `_score`; `shop-orders*` alias → no `_index`).
- `tests/uat/es.rs`: the index-tab scenario now asserts a `N lines` cell is drawn and no `_index`/`_score` header.

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```
→ exit 0, no warnings; 1959 lib tests + example/integration tests pass, 0 failed. The release-only sort perf test did not fail in this debug run.

Live suites (same prefix as the working rules):
```
cargo test --test live --test live_redis --test live_es --test uat -- --ignored --test-threads=1
```
→ live 108 ok, live_es 21 ok, live_redis 51 ok, uat 14 ok, 0 failed.

## Left open

- The summary transform is scoped to grids whose tab searches an index (`GridView::documents`); a free console tab running `GET /x/_search` by hand still draws raw JSON, and so does every SQL/Redis grid. Deliberate: a `varchar` holding an array is the text of that array.
- A `date` cell whose text carries a non-UTC offset (`…+01:00`) also loses its zone suffix in the drawn text; the hover and the set keep the raw value. ES normalises dates to UTC, so the minute drawn is the minute stored.
- Singularising a field name only strips a trailing `s` (`lines` → `1 line`); `category` would read `1 categorys`. Not worth a plural table for the fixture's fields.
- The document pane (Y-45) is untouched; the value pane still shows the raw JSON.

## Commits (branch `kanban/Y-44`, not pushed)

```
e6d795c Y-44: an index tab draws its nested arrays as what they hold
41a8780 Y-44: live and UAT checks for the meta columns and the nested-array cell
f62ab43 Y-44: tests for the document summaries, the date minute and the weak id
00e00f7 Y-44: the grid summarises document fields and shows a date instant without its zone
89701f7 Y-44: hits keep only the meta columns that say something, _id last
```

KANBAN-DONE Y-44
