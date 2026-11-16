# Y-21 — implement report (r1)

Branch `kanban/Y-21`, worktree `/Users/rhino/Work/.worktrees/mssql-ui/Y-21`.
Commits: `ac773fe` store + tree, `43b0aa6` app path + tests, `7b3c0cf` tidy. Not pushed.

## What changed

**Store**
- `src/store/db.rs` — migration 8 `schema_marks` (exactly the script in architecture.md). Existing
  version assertions moved 7 → 8 (`the_migrations_create_every_table_and_record_version_eight`,
  the v1/v2/v3 upgrade tests, the "newer build" message). New test: a v7 file gets the table, keeps
  its starred table, `user_version` becomes 8.
- `src/store/favorites.rs` — `enum SchemaMark { Favorite, Hidden }`, `Store::schema_marks`,
  `Store::set_schema_mark` (signatures as designed; `INSERT OR REPLACE` so one mark per schema,
  `None` deletes). Words stored are `favorite` / `hidden`; a word this build does not know is
  skipped on read. Three store tests.

**UI**
- `src/ui/link.rs` — `Link::schema_marks: BTreeMap<String, BTreeMap<String, SchemaMark>>`.
- `src/ui/tree.rs` — `TreeCtx::schema_marks`, passed to the explorer.
- `src/ui/conn_tree.rs` — `schema_marks` taken out of the link into `TreeCtx`.
- `src/ui/explorer.rs` — `ExplorerAction::SetSchemaMark { database, schema, mark }`; `show_schemas`
  splits the loaded schema list into favourites / unmarked / hidden and draws the database body in
  the designed order (`★ Favorites`, favourite schemas with the star, plain list or collapsed
  `Other schemas (n)`, collapsed `Hidden (n)` only when n > 0); schema context menu with
  `Favorite schema` / `Remove favorite` and `Hide schema` / `Unhide schema` (one mark, each entry
  replaces it); hidden rows keep the `FOLDER_SIMPLE` glyph and `Variable` tone, name in weak text.
  `labelled` now takes a `Name` (`Plain` / `Strong` / `Weak`) instead of the `strong` flag; the
  kind-glyph helper is `mark_kind` (the name `mark` is the schema mark now). Filtering stays on the
  client: no catalog SQL changed, no re-request on a mark change, and the filter box does not move
  a schema between branches.
- `src/ui/app/panels.rs` — `reload_favorites` reads stars and marks on the same path and writes both
  into the link (a half that reads still updates; the failure goes to `favorites_error`);
  `apply_explorer_action` handles `SetSchemaMark` through a new `set_schema_mark` that writes the
  store under the connected server + the database the tree names, then reloads; a refused write sets
  `favorites_error` ("schema marks are not saved: …") and changes nothing.
- `examples/perf_frames.rs` — one added argument to `Explorer::show` (compile only).

**Tests**
- `src/store/favorites.rs`: second mark replaces the first; removing a mark removes only that schema
  (other database/server survive, unmarking twice is Ok); marks read per server and per database.
- `src/store/db.rs`: v7 → v8 keeps rows and gains the table.
- `src/ui/explorer.rs`: hidden schema under a collapsed `Hidden (1)` (and no `Other schemas` branch
  without a favourite), opened row keeps glyph/tone and is weak; favourite first with its star and
  the rest under a collapsed `Other schemas (2)`; the schema menu sends `Some(Hidden)` and, under
  the branch, `None` for `Unhide schema` (and no `Hide schema` entry there); a starred table of a
  hidden schema still under `★ Favorites`; the filter box leaves a schema in its branch.
- `src/ui/app/tests/panels.rs`: end-to-end through the real panels — right-click a schema row,
  `Hide schema` writes the mark under the connected server and the database the tree names, reads
  back into that link, the row moves under `Hidden (1)`, no further `Command::Explore` goes out,
  then `Unhide schema` removes the row and puts the schema back; and a store that refuses marks
  leaves the link and the store as they were and says so in the status line.
- `src/ui/app/tests/mod.rs`: `store_that_takes_no_marks` (triggers that refuse INSERT/DELETE, rows
  kept).

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Passes: fmt clean, clippy clean (`--all-targets -D warnings`), 1607 lib tests + all integration
suites ok, 0 failed. The release-only `a_million_number_rows_sort_in_under_a_second` is
`#[ignore]`d and did not run in this debug run; it was not touched.

## Left open / decisions

- The `Other schemas (n)` and `Hidden (n)` headers are drawn as plain text, like the existing
  `★ Favorites` header, without the schema glyph — a grouping header, not a kind branch. Say the
  word and the glyph is a one-line change.
- The `(n)` counts the schemas in that branch, not the ones the filter box lets through; the filter
  box never filters schema rows (it did not before either), it only hides rows.
- Marks are loaded on the same events the stars are (context change, and after a mark write); a
  connection that never reported a context has no server name to read marks for — same as stars.
- Card checkboxes in `.kanban/4-implement/Y-21-schema-marks.md` left for the overseer.

KANBAN-DONE Y-21
