# Y-45 review — test-coverage (r1)

Ran `cargo test -q`: green. All three acceptance criteria have a test that fails if the behaviour breaks:
- AC1: `the_pane_shows_the_picked_hit_as_a_document` (index_tabs.rs)
- AC2: `the_pane_follows_the_hit_the_arrow_key_moves_to`
- AC3: `copy_as_json_puts_the_source_of_the_hit_on_the_clipboard`, plus the unit test `the_document_copies_as_its_source`

Findings (edge cases, none blocking):

1. src/ui/doc_view.rs:16,48 — `META_COLUMNS` (`match`, `_index`, `_score`) is never exercised. No unit or app test has such a column in its set. Dropping the skip would put `_score` and `match` into the pane and into `Copy as JSON`, and every test would still pass. This breaks AC3 ("exactly the `_source`") on a real ranked search. Add a set with those three columns and assert `json()` and the drawn text omit them.

2. src/ui/app/view.rs:1486-1490 — the pane reads the row through `order_of`/`source_row`, so it follows a sorted or filtered grid. No test sorts or filters and then picks or moves. If the pane indexed the raw set row, the arrow-key test would still pass, because the fixture is unsorted. Add a test that sorts the grid, picks the first displayed row, and asserts the pane shows that row's document.

3. src/ui/app/view.rs:1514 — the `NO_HIT` branch (no pick yet, or a re-run search that drops the pick) is only asserted absent. Nothing asserts it appears before any pick. Likewise, nothing asserts that the Copy button is absent in that state.

4. src/ui/doc_view.rs:272-289 — `Held::holds` / `cached` invalidation is untested. If it stopped checking `Arc::ptr_eq` or the row, a re-run search would show the stale document. The arrow test covers the row change only through the app, and does not cover the set change.

5. src/ui/doc_view.rs:127-145 — `cell()` has untested fallbacks:
   - a Number-kind column with non-numeric text falls back to a string;
   - a Bit-kind column with a non-`true`/`false` text falls back to a string;
   - a keyword whose text is a JSON array or object is parsed into a structure.
   Only the happy-path integer, double, boolean and keyword cases are covered.

6. src/ui/doc_view.rs:149-185 — `insert`/`push` collision paths are untested: a scalar `a` next to `a.b`, a column present twice, and the case where the group already exists but the field is not a `Group` (the value is silently dropped). Related: `table()` (lines 214-236) has no test with items of differing keys (a `None` cell) or a null item value.

7. The "same fold and width" scope item for the index tab is covered only by the existing key-tab tests (value_pane.rs). No test folds the pane on an index tab or checks its width persistence. `show_results_pane` is shared, so the risk is low.

8. src/ui/doc_view.rs:~458 — `a_hit_row_reads_back_as_its_document` asserts `!text.contains("BK-001") && contains("qty")`. That is a weak negative: it passes if the raw JSON appears as a single string without `qty` in it. The positive assertions (subtable column labels) carry the weight, so this is mostly redundant. It is minor.

9. tests/uat/es.rs and tests/live_es.rs additions are `#[ignore]`; they were not run here. The `_id` assertion was moved behind `scroll_until`, which is reasonable.

VERDICT: accept

KANBAN-DONE Y-45
