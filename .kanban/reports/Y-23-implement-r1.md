# Y-23 — implement r1

## Changed

| File | What |
|---|---|
| `src/ui/explorer.rs` | `const NEW_QUERY: &str = "New query"`; variant `ExplorerAction::NewQuery { database, schema: Option<String>, table: Option<String> }`; `New query` as first entry of the database menu (`show_database`), `schema_menu` and `object_menu` (tables and views, so also ★ Favorites); helper `new_query(database, schema, table)`; `pub fn new_query_sql(schema, table)` → `SELECT TOP (1000) *\nFROM [schema].[table];\n` via the existing private `qualified_name` |
| `src/ui/app/panels.rs` | `apply_explorer_action` arm for `NewQuery`; helper `open_new_query_tab` next to `open_table_tab`: sends `Command::UseDatabase(database)` to that profile only when its session context runs in another database, then `tabs.add_for(Some(profile_id))` (new tab, shown), sets title (table → name, schema → `database.schema`, database → `database`) and text (`editor.set_text`), cursor at the end with `editor.reveal(end)` |
| `src/ui/explorer.rs` (tests) | `queries_asked` helper + `new_query_asks_for_the_database_schema_or_table_of_its_row`: right-click on `Sales` / `dbo` / `Orders`, asserts the entry is there, is the first entry of that menu (above the entry that used to be first), and asks for `("Sales", None, None)` / `("Sales", Some("dbo"), None)` / `("Sales", Some("dbo"), Some("Orders"))` |
| `src/ui/app/tests/panels.rs` | 4 tests: fresh tab (count +1, bound to the profile, shown, titled `orders`, prefilled, cursor at end, previous tab's text untouched); schema/database title + empty text; `UseDatabase` sent once from `master`, none when already in `sales`; read-only connection opens the tab too and sends no run |

## Verification

```
cargo fmt --check && cargo clippy --all-targets -q -- -D warnings && cargo test -q
```

Exit 0. `cargo test -q`: 1630 passed / 0 failed (lib), plus integration suites all ok (106 + 19 + 31 + 13 ignored = live/UAT suites, untouched). No release-only perf test ran under `cargo test` (they are `examples/`), so nothing to report there.

## Commits (local, not pushed)

- `a6208aa Y-23: New query menu entry and tab helper`
- `<HEAD> Y-23: tests for New query from the tree`

## Left open

- Nothing in scope. The card's "kittest" wording is met by the object-tree's own UI test (`ctx.run_ui` with right-click + click on the painted menu entry), the harness every other tree-menu test uses; no `tests/uat` scenario was added — the brief bounds the change to `explorer.rs`, `panels.rs` and their tests.
- Cursor-at-end is asserted through `Editor::revealing()` (the same seam `reveal_puts_the_cursor_at_the_character` in `src/ui/editor.rs` proves renders).

KANBAN-DONE Y-23
