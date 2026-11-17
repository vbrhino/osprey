# Y-44 review r2 — test-coverage

`cargo test -q`: green (1962 unit + integration; live tests ignored). I did not run fmt or clippy.

## r1 findings

| # | state |
|---|---|
| 1 export | fixed: `Format::Json` export asserted to carry `A-1` and not `2 lines` |
| 2 SCORING_CLAUSES | fixed: loop over all 10 clauses, nested `bool.must`/`should`, `function_score`, `None` body, bad JSON |
| 3 filter context | fixed and pinned: `filter`/`must_not`/aggs and a field named `match` give no `_score`. Console test added in `index_query.rs` |
| 4 array summary | fixed: table covers dotted path, singular and plural, `status`, `city`/`cities`, `box`, mixed and nested arrays |
| 5 `{1 field}`, `{0 fields}`, `[abc` | fixed |
| 6 date tooltip and shape | fixed: hover asserted for date; fraction, offset, `date_nanos` and near-misses incl. non-ASCII. For `lines`, `hovered` asserts the raw JSON on hover |
| 7 keyword column stays raw | fixed |
| 8 weak `_id` | partly fixed: app-level test asserts `2 lines` and the `_id`/row number are weak. The "no `_id` column → None" and key-tab arms of `weak_column` are still untested |
| 9 non-index tab wiring | NOT fixed |
| 10 scalar list | fixed: short list, non-string items, 20/21 items, multi-byte cut |
| 11 `spans_indexes` | fixed: no `_index`, and one hit missing it |
| 12 column order | fixed: combined `match`/`_index`/`_score`/fields/`_id` test |
| 13 UAT positive control | fixed: `sees_exactly("_id")` at es.rs:66 |
| 14 live `lines` | accepted as-is (covered at app level and in the UAT) |
| weak test `columns().len()==1` | fixed: asserts the name |

## Still open

1. src/ui/app/tests/index_tabs.rs — no test that a non-index tab (SQL/Redis result with a JSON `varchar`) stays raw through `show_results`. `documents` is wired in two places in view.rs (`column_widths` call and `GridView`), both from `tab.index().is_some()`. If either is always true, a SQL result holding `[{"a":1}]` shows `1 a`, and no test fails. Only the grid-level `documents: false` test exists. Add one app test: SQL tab with a JSON cell draws the raw text, and the `_id`-named column on a SQL tab is not weak (covers `weak_column`'s `_ => None` arm).

No new defects from the fixes.

VERDICT: rework

KANBAN-DONE Y-44
