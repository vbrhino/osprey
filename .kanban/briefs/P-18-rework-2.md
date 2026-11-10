# P-18 — App: catalog, completion, quick search, definitions

You implement card P-18 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/P-18-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Wire the catalog, completion, palette and definitions into `src/ui/app.rs`, plus the two explorer entries.

## Constraints
- Catalog cache: `HashMap<DbKey, Vec<CatalogObject>>`, filled only from events.
- Explorer: the `ScriptDefinition` and `SetConfirmWrites` variants and the `confirm_writes` argument of
  `show`, exactly as in `architecture.md`.

## Boundaries
`src/ui/app.rs`, `src/ui/explorer.rs` (the two menu entries and the action variant).

## Acceptance criteria
- [ ] on `ContextChanged`: `LoadCatalog` for the database unless cached for that `DbKey`; `Catalog` events fill the cache; the editor and palette get the current database's objects
- [ ] Ctrl+P opens the palette; `SelectTop` → editor text `select_top_sql` and run; `Definition` → `Command::Definition`; `InsertName` → inserted at the editor cursor
- [ ] `GoToDefinition` resolves the identifier in the catalog (schema optional; `dbo` first) and sends `Definition`; unknown → status `not found: <name>`
- [ ] a `Definition` answer replaces the editor text (P-24 moves it to a new tab); `DefinitionFailed` → status in red
- [ ] explorer: `Script definition` on objects → `ExplorerAction::ScriptDefinition` → `Definition`; `Confirm writes` (checked when on) on databases → `SetConfirmWrites { database, on }` → stored for that database

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.
- Never put a real hostname, user or password in code or tests: use `example.test`, `sa`, `secret`.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).
Never connect to a server on port 1433: on this machine it is a tunnel to a client's server.


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
# P-18 review — test-coverage, round 1

`cargo test -q`: 544 passed, 0 failed.

## Findings

1. `src/ui/app/tests/catalog.rs:349-368` — `a_name_from_the_search_lands_where_the_editor_cursor_stood` puts the cursor at the **end** of the buffer (`typed("SELECT * FROM ")`), so `insert_at_cursor` appending to the end passes too. Its own comment names that bug. Fix: put the cursor mid-buffer (type `SELECT * FROM  WHERE 1=1`, move the cursor back with arrow keys or click before `WHERE`) and assert the name lands there. A non-ASCII char before the cursor would also cover the char-to-byte step (`app.rs` `insert_at_cursor`).
2. `src/ui/app/tests/catalog.rs:437-474` — `a_definition_answer_replaces_the_buffer…` starts with an empty editor, so an append, or a set only when empty, passes. AC: "replaces the editor text". Fix: set `app.editor.text` to something before the answer and assert it is gone.
3. `src/ui/app/tests/catalog.rs:391-397` — the explicit-schema case has only `sales.Orders` in the catalog, so a `go_to_definition` that ignores the given schema (or falls back to `dbo`/any schema) still passes. Missing: `go_to_definition(Some("dbo"), "Orders")` with only `sales.Orders` → nothing sent, status `not found: Orders`. AC: "schema optional", so a given schema must restrict the match.
4. `src/ui/app/tests/catalog.rs:268-271` — `!names(&drawn, "▦ dbo.Invoices")` is vacuous: no test seeds `Invoices` in any database, and the query `ord` would not match it anyway. It catches nothing. The cross-database case is in `a_catalog_answer_belongs_to_the_database_it_names`. Drop it, or seed `Orders` in another database and assert it is not offered.
5. `src/ui/app/tests/catalog.rs:473` — `assert!(!shown_in_red(&app, "permission denied"))` is trivia: no failure was ever shown in that test. The behaviour it seems meant for, a `Definition` answer clearing an earlier `definition_error` (`app.rs` `Event::Definition` arm), is untested. Fix: raise a `DefinitionFailed` or `not found` first, then answer, then assert the red line is gone.
6. `src/ui/app.rs` `Event::DefinitionFailed { .. } if *request_id == self.definition_id` — the stale-id guard on failures is untested. Only `Definition` has a stale case. A stale `DefinitionFailed` would put a red error over a source that did load. Add the mirror of the stale-answer test.
7. `src/ui/app/tests/catalog.rs:510-543` — `the_tree_writes_confirm_writes_for_the_database_it_names` checks the store and the bar but not `confirm_writes_by_database["reporting"]`. If `remember_confirm_writes` stops updating the map, the menu stays unchecked after the click, the next click sends `on: true` again, and the setting can never be turned off. Assert the map after each toggle.
8. `src/ui/explorer.rs:290-298` and `:503-508` — no test clicks `Confirm writes` or `Script definition` to get the action. `a_tree_database_menu_offers_confirm_writes` and `a_tree_leaf_offers_its_source` only assert that the labels are drawn. The checkbox's `on` (read from `frame.confirm_writes`, flipped by the checkbox) and the `database/schema/name` the menu fills in are logic in the draw path. A wrong `on`, or the wrong database from the menu, passes every test. The right-click helpers already exist: one more `click_in` on the entry plus a `sent_definition` / store assertion closes the gap. The table/view `object_menu` entry (`:503`) is not covered even for being drawn.
9. `src/ui/app/tests/catalog.rs:547-582` — `the_tree_shows_the_stored_confirm_writes_of_every_database` asserts `master == false`, which the store (none) and the bar (off) both give. The rule "the database queries run in keeps what the bar shows" (`show_confirm_writes_of`, last two lines) is never tested against a store value it overrides. Low; add one case where the bar and the store differ, or drop the special case.



