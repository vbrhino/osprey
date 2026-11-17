# Y-44 implement r3 — rework of the r2 review

r2 commits `d3dcdf7`…`ea93080` stay on the branch; r3 adds `56f560b`. Nothing pushed, worktree clean.

## What changed

| File | Change |
| --- | --- |
| `.kanban/architecture.md:456-457` | `column_widths` contract now lists the parameter the grid measures summaries with: `… formats: CellFormat, documents: bool) -> Vec<f32>`. |
| `.kanban/architecture.md:915-922` | The `ui/grid.rs` contract block lists `GridView`'s public fields as they are (`extent`, `open`, `links`, `changed`, `formats`, `weak`, `documents`) and `show_grid` as `widths: &mut [f32] … forms: &mut Forms`. The block was stale for the cards before Y-44 as well; it now matches the code. |
| `src/ui/app/tests/table_tabs.rs` | `a_table_tab_draws_its_json_cell_as_text_and_its_id_column_as_a_value`: a SQL table tab whose `nvarchar` holds `[{"a":1}]` draws that text (not `1 a`), and its column named `_id` is drawn in the same colour as the value beside it, not weak. |

The new test is the converse the r2 review asked for: `documents` and `weak_column` are wired in `src/ui/app/view.rs` from `tab.source`/`tab.index()`, and before it only the index-tab arm was pinned at app level. It fails if `documents` is made always-true (the JSON cell would draw `1 a`) or if `weak_column`'s `_ => None` arm stops returning None (the `_id` cell would go weak).

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```
exit 0 — 1963 lib tests, plus the example and integration suites, 0 failed, no warnings. The release-only sort perf test is not run by this debug command and was not touched.

Live suites (the card runs ES queries):

```
MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' \
REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' \
ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!' \
cargo test --test live --test live_redis --test live_es --test uat -- --ignored --test-threads=1
```
`live` 108 passed, `live_es` 22 passed, `live_redis` 51 passed, `uat` 14 passed, 0 failed.

## Open points

- `weak_column`'s key-tab arm is still only covered through the Redis key tests (`a_list_key_counts_its_elements_from_zero_in_weak_text`), and its "index set without an `_id` column" case has no test; an Elasticsearch hits set always carries `_id`.
- Summaries stay scoped to index tabs: a free console tab running `GET /x/_search` by hand draws raw JSON cells, while its meta columns are suppressed (`the_console_shows_the_columns_of_the_request_it_runs` pins that half).
- A `date` cell with a non-UTC offset loses its zone suffix in the drawn minute; the raw value stays in the set, in copy/export and on hover.
- `plural`/`singular` are English heuristics, not a dictionary: `data` → `2 datas` reads wrong, and non-English field names are as good as the rule. The count in front carries the meaning.
- Other contract blocks of `.kanban/architecture.md` were not touched; only the two the review named. `es/reply.rs`'s listed contract (`shape`) is unchanged by this card, and its new `pub const ID_COLUMN` is not listed there.
- Document pane (Y-45) untouched; the value pane still shows raw JSON.

KANBAN-DONE Y-44
