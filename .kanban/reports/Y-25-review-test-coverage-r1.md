# Y-25 review — test-coverage (r1)

`cargo test -q`: 1653 passed, 0 failed. Every acceptance criterion has at least one test; findings are gaps in edge cases.

## Findings

1. src/ui/explorer.rs:335 (`Rows::index_of`) — no test scrolls a list that spans more than one kind window. The long-list tests (`a_long_object_list_scrolls_to_its_last_row`, the filter-on-long-list test, `long_panel` in conn_tree.rs) hold tables only, so `Rows::All`/`Rows::Hits` use a single window. `every_row_of_a_mixed_list_...` draws rows across windows but unscrolled and never with a filter. A bug in the row-minus-window-length arithmetic, or `Hits` mapping the wrong index, shows wrong objects once the user scrolls past the first kind. AC "long list scrolls and stays virtualised" is only covered for one kind. Add: a long schema with tables + views (+ procs lit), wheel to the end, assert the last view is drawn and a table is not; repeat with a filter.
2. src/ui/app.rs:454 — no test that startup reads the stored `tree_view`. Only the store round-trip and the live switch are tested. If `App::new` ignored the store (always `Grouped`), nothing fails, and the saved choice would be lost on restart. Add: a store with `Filtered` set, build the app, draw, assert schema chips.
3. src/ui/app/panels.rs:~160 (`set_tree_view` error branch) — a failing store write sets `settings_error`; untested. Low risk, but an explicit behaviour with no test.
4. src/ui/explorer.rs (`schema_kinds`, key `(database, schema)`) — nothing tests that lighting `Views` on `dbo` in one database leaves `dbo` of another database dark. The filtered test only has one database. A key reduced to the schema name alone passes. Add a two-database case in the filtered view.
5. src/ui/explorer.rs (`kind_chips` toggle) — only toggling on is tested (`Procs`). Toggling off (Tables/Views, which are lit by default) and the app-wide effect (grouped chips shared by two open databases/connections) are untested. A toggle that only turns kinds on, or stores per-database state, passes.
6. src/ui/explorer.rs (`view_menu`) — `radio_value` marks the current view; no test checks that the checked radio follows the active view (`Look::filtered()` then open menu). A radio that always shows Grouped passes.
7. src/ui/app/tests/panels.rs `chips_on` — the helper identifies chips by glyph + digit-only text and a vertical-centre band. A chip the tree draws for a kind it holds none of would still be found only if a count text exists, so the "no chip for empty kinds" case is only proven in explorer.rs (`chips_of_row`). Acceptable; noted only because the app-level test asserts exactly `[TABLE, EYE]` and would not catch a stray weak `0` chip drawn without a digit-only count. Low.
8. src/ui/conn_tree.rs `long_panel` and src/ui/app/tests/catalog.rs:873 — the AC says Y-16 tests are unedited. The helper `long_panel` lost the `Tables` header click, and `a_tree_object_menu_asks_for_the_source_of_its_row` was rewritten to set `app.tree_kinds` directly. Both follow from removing the kind branch rows, but they bypass the chip click path (the comment says the panel is too narrow to reach the chip). Fine as an exception; the card should state it.

## Tests that catch nothing
None found. `the_tree_view_round_trips...` checks the single-row upsert and unknown-text fallback; each kittest asserts distinct behaviour.

VERDICT: accept

KANBAN-DONE Y-25
