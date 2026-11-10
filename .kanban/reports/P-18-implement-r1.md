# P-18 — implement r1

## Changed

| File | What |
|---|---|
| `src/ui/app.rs` | catalog cache `HashMap<DbKey, Vec<CatalogObject>>` filled only from `Event::Catalog`; `ContextChanged` → `LoadCatalog` unless cached for that `DbKey`; `Palette` + Ctrl+P; palette actions (`SelectTop` → `select_top_sql` in the buffer and run, `Definition` → `Command::Definition`, `InsertName` → inserted at the cursor held when the search opened); `GoToDefinition` resolved in the catalog (schema optional, `dbo` first, server's spelling) else status `not found: <name>`; `Definition` answer → `editor.set_text`, `DefinitionFailed` → `definition_error` in red; `definition_id` retires stale answers; `set_confirm_writes` / `remember_confirm_writes` / `show_confirm_writes_of` for the tree's per-database check marks; `show_editor` (editor over the current catalog) and `show_search` split out of the frame |
| `src/ui/explorer.rs` | `ExplorerAction::ScriptDefinition` and `SetConfirmWrites`; `show` gains `confirm_writes: &BTreeMap<String, bool>`; `Confirm writes` checkbox in the database menu (checked from that map); `Script definition` in the table/view menu and a new context menu on procedure/function leaves |
| `src/ui/app/panels.rs` | carries the two new explorer actions to `request_definition` / `set_confirm_writes` |
| `src/ui/app/run.rs` | the confirm-writes load and the bar toggle also update the per-database map (`remember_confirm_writes`) |
| `src/ui/app/view.rs` | `explorer.show` gets the map; `definition_error` joins the red status line |
| `src/ui/app/tests/catalog.rs` (new) | 12 tests: catalog asked once per `DbKey`, answer filed under the database it names, Ctrl+P over the current objects, editor completion from the same cache, SelectTop runs, source asked for an unreadable object, name inserted at the cursor, definition resolved as the catalog spells it, `dbo` first, unknown name in red, answer/stale answer, refused definition in red, tree menu entries (database checkbox, leaf Script definition) |
| `src/ui/app/tests/mod.rs`, `gate.rs` | harness only: a context change now also sends `LoadCatalog`, so `sent_execute` steps over non-run commands and one gate assertion uses the existing `no_run_sent` |

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy no warnings, `544 passed; 0 failed; 4 ignored` (lib), doc/integration suites ok, 43 live tests
stay ignored — no server was contacted.

Committed on this branch: `7a97383 P-18: App: catalog, completion, quick search, definitions`. Not pushed.

## Open

- `EditorAction::Explain` is still not wired into the frame — P-21's card.
- A definition replaces the buffer; P-24 moves it to a new tab.
- The cursor a search name is inserted at is the editor's cursor at the moment Ctrl+P opened the
  search (`egui`'s focused `TextEditState`); the palette's own box has the focus by the time the
  choice arrives, so the position is taken once, on opening.
- Identifier matching is ASCII-case-insensitive (`eq_ignore_ascii_case`), which is what a default
  SQL Server collation means for the names that matter here.
- The catalog cache is keyed by `DbKey` and survives a reconnect: a database already read is not
  read again until the app restarts.

KANBAN-DONE P-18
