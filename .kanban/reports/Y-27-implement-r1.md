# Y-27 — implement report (r1)

## What changed

**Store**
- `src/store/recents.rs` (new) — `RecentObject { schema, name, last_used, uses }`,
  `Store::recent_objects(server_name, limit)` (per-database `ROW_NUMBER`, newest first, capped per
  database) and `Store::touch_object(key, schema, name)` (upsert: `last_used = now`, `uses = uses + 1`).
- `src/store/db.rs` — migration 9 `recent_objects` exactly as architecture.md; version assertions
  8 → 9; new test `a_version_eight_file_gets_its_recent_table_and_keeps_its_rows`.
- `src/store/mod.rs` — `pub mod recents;`.

**Tree**
- `src/ui/link.rs` — `Link::recents: BTreeMap<String, Vec<RecentObject>>`.
- `src/ui/tree.rs` — `TreeCtx` gains `recents` and `now_ms`; `TreeLook` gains `now_ms` (the moment of
  the frame, carried to the tree instead of a positional argument next to the profile id).
- `src/ui/conn_tree.rs` — fills both from the link and `look`.
- `src/ui/explorer.rs` — `RECENT` header (`CLOCK_COUNTER_CLOCKWISE`), `Explorer::show_recent` above
  `show_starred`, `show_recent_row` (name senses clicks → `OpenTable`, age weak at the right edge,
  one `ui.horizontal` line so `tree_row_height` still virtualises), `age_text` (`today` /
  `yesterday` / `N d`), the row carries its star when the table is starred.

**App**
- `src/ui/app/panels.rs` — `RECENT_LIMIT = 10`, `reload_recents` (loads into `Link::recents` the way
  `reload_favorites` loads stars), `touch_recent` (the one place that touches, then reloads); called
  from `open_table_tab` and from `open_new_query_tab` when the row is a table.
- `src/ui/app.rs` — `recents_error` field; palette `SelectTop` (tables and views only) touches.
- `src/ui/app/events.rs` — `ContextChanged` reloads recents next to the stars.
- `src/ui/app/view.rs` — `now_ms()` into `TreeLook`; `recents_error` in the status line, right after
  `favorites_error`.
- `examples/perf_frames.rs` — `TreeCtx` gained two fields; the example builds them empty.

**Tests**
- `src/store/recents.rs` — touch twice is one row with `uses = 2` and the later time; newest first
  and the limit cuts per database, not per server; another server sees none.
- `src/store/db.rs` — v8 file keeps its star and its mark, gains the table, `user_version` 9.
- `src/ui/app/tests/recents.rs` (new, in `tests/mod.rs`) —
  `every_way_a_table_opens_records_it_once` (tree click, New query, palette Enter: one row, `uses = 1`,
  and the link cache shows it),
  `recent_tables_show_above_favorites_newest_first_with_their_age` (Recent above ★ Favorites, row
  order, `today`/`yesterday`/`5 d`, age at the right of the row),
  `clicking_a_recent_row_opens_its_rows`,
  `a_database_without_recent_tables_shows_no_recent_row`,
  `a_refused_touch_still_opens_the_table_and_says_so`.

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```
fmt clean, clippy clean, `1665 passed; 0 failed; 6 ignored` (lib) plus the integration suites
(3 + 3 + 2 + 7 + 16 passed, the live/uat ones ignored).

The card changes no server query, but the live SQL suite was run anyway:

```
MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' \
REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' \
ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!' \
cargo test --test live -- --ignored --test-threads=1
```
→ `108 passed; 0 failed`. The release-only sort perf test was not touched and did not run.

Commits (local, not pushed): `6932367` store + migration, `afa786d` recents reach the tree and the
three touch sites, `de79606` the Recent branch and its tests.

## Left open

- `RecentObject` has no kind (architecture fixes the struct), so a recent **view** is drawn with the
  table glyph, like a starred table. Splitting the glyph would need a `kind` column.
- The touch needs the connection's `server_name`; a link still connecting has no context yet, so the
  first click on a table during connect is not remembered.
- A separate `recents_error` slot is shown in the status line directly after `favorites_error`
  ("recent tables are not saved: …"), rather than reusing the favourites slot, so a recents failure
  cannot be cleared by a successful star read.
- The `Recent` on/off entry of the Preferences menu (Y-29) is not here; the branch is always drawn
  when the list is not empty. No clearing of recents (out of scope).

KANBAN-DONE Y-27
