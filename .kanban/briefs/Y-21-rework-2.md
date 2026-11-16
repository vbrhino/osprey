# Y-21 — Hide schemas, favourite schemas, the rest out of the way

You implement card Y-21 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding; section "Tree look and schema marks" is yours) and the card `.kanban/*/Y-21-*.md`
(acceptance criteria). Nothing else on the board concerns you.

## Goal
Owner: "er zijn bepaalde schema's die voor mij niet interessant zijn. Evt favorites takken en non-favorites
hiden." A schema can be marked favourite or hidden; the database body puts favourites first and moves the
rest out of the way, with a way back for every hidden schema.

## Constraints
- Store, migration 8 (MIGRATIONS has 7 scripts), the API and the key in architecture.md "Tree look and schema
  marks" are binding. Keyed like `favorite_tables`: `server_name` + database (DbKey), not profile id. Put the
  store code in `src/store/favorites.rs` next to the table stars.
- Load the marks into `Link::schema_marks` on the same path `reload_favorites` loads the stars
  (`src/ui/app/panels.rs`), and handle `ExplorerAction::SetSchemaMark` next to `ToggleFavorite`: write the
  store, then reload. Errors go to `favorites_error`.
- Filter on the client, from the schema list already loaded (`Node::Schemas`): never add a WHERE to the
  catalog SQL, never re-request on a mark change.
- Database body, in order:
  1. `★ Favorites` (starred tables, unchanged; a starred table in a hidden schema still shows here),
  2. favourite schemas, name with the star in front (accent, like a starred table), alphabetical,
  3. the other non-hidden schemas: plain when the database has no favourite schema; under a collapsed
     CollapsingHeader `Other schemas (n)` when it has one,
  4. `Hidden (n)` CollapsingHeader, collapsed by default, only when n > 0; its schemas in weak text, still
     expandable.
- Schema context menu: `Favorite schema` or `Remove favorite`; `Hide schema` or `Unhide schema`. A schema is
  favourite or hidden, never both (one mark).
- The explorer filter box does not change which branch a schema sits in.
- Keep Y-20's glyph and tone on every schema row, also under `Hidden (n)`.

## Boundaries
`src/store/db.rs` (migration), `src/store/favorites.rs`, `src/ui/link.rs`, `src/ui/tree.rs`, `src/ui/explorer.rs`,
`src/ui/conn_tree.rs` (pass `schema_marks` into `TreeCtx`), `src/ui/app/panels.rs` and their tests.

## Standards
- Every test catches a plausible bug; name it in one comment line above the test. No test for coverage only, no two tests for the same bug, never test a private helper directly.
- One-line `///` doc on every new item, saying what it is, not what it was.
- `cargo fmt`, clippy `-D warnings`; no `unwrap()` outside tests.

## Verification
`cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q` (known: the release-only
sort perf test `a_million_number_rows_sort_in_under_a_second` may fail in debug; say so, do not touch it).

## Working rules
- Commit after every step that compiles (`git add -A && git commit -m "<id>: <step>"`).
- Edit files with your edit/write tool, never with a long heredoc in bash.
- Build in this worktree's own `target/`; never set `CARGO_TARGET_DIR` to a shared dir.
- `src/ui/app.rs` holds the struct, constructors and `impl eframe::App`; methods go to `src/ui/app/*.rs` by
  concern, tests to `src/ui/app/tests/*.rs`.
- Tests never touch the real data dir, the real OS keychain or a real vault file: use temp dirs and the
  existing seams (`trait Vault` in `src/store/secrets.rs`, `Keychain` fn pointers in `src/ui/app.rs`).
- Test servers: SQL Server 127.0.0.1:14330, Redis 127.0.0.1:16379, Elasticsearch 127.0.0.1:19200, password
  `Local_Test_9!`. Never port 1433. Live: prefix `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330
  MSSQL_TEST_PASSWORD='Local_Test_9!' REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379
  REDIS_TEST_PASSWORD='Local_Test_9!' ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!'`
  to `cargo test --test <live|live_redis|live_es|uat> -- --ignored --test-threads=1`.


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
# Y-21 review — test-coverage (r1)

Scope: `git diff build...HEAD`. Tests were not re-run; judged by reading.

Criteria covered by a test that would fail on regression: store round-trip/replace/None/other server (`a_second_mark_replaces_the_first`, `removing_a_mark_removes_only_that_schema`, `schema_marks_are_read_per_server_and_per_database`), v7 migration, Hide/Unhide kittests incl. no `Explore` resend, favourite-first + `Other schemas (n)` + no branch without favourite, starred table in hidden schema, failing write leaves tree + status line.

## Findings

1. src/ui/explorer.rs `schema_menu` (~l.778-815) — the favourite entries are untested. `the_schema_menu_marks_a_schema_hidden_and_back` only clicks `Hide schema` / `Unhide schema`; it only checks that `Favorite schema` is *listed*. Nothing clicks `★ Favorite schema` (expects `Some(Favorite)`) or `Remove favorite` on a favourite schema (expects `None`). A swapped mark, or an inverted `(mark != Some(Favorite)).then_some(..)`, passes every test. This is the only path that creates a favourite schema from the UI.

2. src/ui/explorer.rs `show_schemas` — order "Hidden (n) at the bottom" is not asserted. The favourite test checks favourite above `Other schemas`; the hidden test has no favourite. No test draws favourite + other + hidden together and checks `Hidden` sits below `Other schemas`. Reordering the two `CollapsingHeader` blocks passes everything. Card scope names this order explicitly.

3. src/ui/explorer.rs `show_schemas` — `!other.is_empty()` guard untested. With a favourite and no unmarked schema, no empty `Other schemas (0)` branch may appear. No test covers it.

4. src/ui/app/panels.rs `reload_favorites` — rewritten, only the old path partly tested. New behaviours with no test: (a) `schema_marks` read fails → error text `schema marks are not shown: …`, favourites still loaded; (b) stars read fails → marks still loaded (old code left the link untouched on any failure; the existing `store_that_reads_no_favorites` test does not assert marks either way); (c) both fail → favourites error wins. A regression that drops marks on a stars failure, or the reverse, is uncaught.

5. src/store/favorites.rs `schema_marks` — the "unknown mark word is skipped" branch (`SchemaMark::parse` → `None`) is untested. The `CHECK` constraint makes it unreachable from `set_schema_mark`, so either test it with a row inserted past the check (or drop the CHECK for a forward-compat reason) or accept it; today it is dead-ish, unverified code. Low severity.

6. src/ui/explorer.rs — marks are keyed per database in the tree (`schema_mark(marks, database, schema)`), but no explorer test has two databases with the same schema name and a mark on only one. A lookup that ignores `database` passes. Store test covers the keying; the tree lookup is uncovered. Low severity.

7. src/ui/app/tests/panels.rs `a_schema_mark_the_store_refuses_leaves_the_tree_as_it_was` — only the `Some(Hidden)` (INSERT) write fails; the trigger for DELETE (`unmark_refused`) is installed but never exercised. An Unhide whose failure is swallowed would pass. Add a second action with `mark: None`.

## Test-quality notes (no action needed)
- No test is trivia or duplicate; `the_filter_box_leaves_a_schema_in_its_branch` guards a plausible bug (filter surfacing hidden schemas).

Findings 1 and 2 leave card behaviour (favourite menu path; hidden-at-bottom order) with no failing test.




