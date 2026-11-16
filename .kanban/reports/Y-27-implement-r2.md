# Y-27 — implement report (r2)

Round 2 works through the three r1 reviews. Architecture said **rework** (one finding); code-guidelines
and test-coverage accepted with findings. All are addressed.

## What changed

**Architecture finding 1 — "Script as" never touched (scope line lists four paths, only three touched)**
- `src/ui/app/panels.rs` `show_script` — the answer's `ScriptSubject::Table { schema, name, .. }` (a
  table *or* a view) is touched once the script really opens; `ScriptSubject::Routine` is not, so no
  kind leaks into `ExplorerAction::ScriptAs` and procedures stay out of scope.
- `src/ui/app/tests/recents.rs` `scripting_a_table_records_it_and_a_procedure_does_not` — drives the
  `ScriptSubject` request/answer for a table and a procedure and asserts the store holds only the table.
- The three-path loop test is renamed `a_table_opened_by_tree_query_or_palette_is_recorded_once` (it is
  no longer "every way").

**Architecture finding 2 — palette arm mutated `self.active`**
- `src/ui/app.rs` — the `SelectTop` arm reads `self.tabs.active().profile_id` instead of
  `sync_active_tab()`; the touch is side-effect free again.

**Code-guidelines**
- `src/ui/history.rs` — `DAY_MS` becomes `pub(crate)`; `src/ui/explorer.rs` uses it instead of its own
  copy (third copy removed; `store/history.rs` keeps its private one, that file is outside this card).
- `src/ui/explorer.rs` `age_text` — returns `Cow<'static, str>`: `today`/`yesterday` no longer allocate
  per row per frame. Also dropped the dead `.max(0)`: `saturating_sub` already clamps a future
  `last_used` to 0 (the new age test pins that behaviour).
- `src/ui/app/panels.rs` `touch_recent` — the `DbKey` is built once and reloaded through
  `&key.server_name`; no second clone.
- `src/store/recents.rs` — stray trailing comma in `params![…]` gone.
- Blank lines between the added methods: left as they are — every method in this `impl App` is
  separated by nothing but the next `///` (e.g. `reload_favorites` → `apply_explorer_action`), and
  rustfmt keeps it that way.

**Test-coverage**
- Tiebreak: `src/store/recents.rs` `tables_used_at_the_same_moment_keep_one_order` — three rows at the
  same `last_used` come back by name (dropping `ORDER BY …, name` returns insertion order).
- Age boundaries and clock skew, through the drawn rows (not the private helper):
  `the_age_of_a_recent_row_counts_whole_days` seeds `now`, 23 h 59, 24 h, 47 h 59, 48 h and a time in
  the future, and reads the age painted beside each row with the new `age_beside` helper →
  `today`, `today`, `yesterday`, `yesterday`, `2 d`, `today`.
- Failed read path: `a_recent_list_that_cannot_be_read_is_said_and_retired` — `recent_objects` dropped,
  a context change says "recent tables are not shown", the table back and a second context change
  retires it.
- Findings 5 (palette Enter → action, already covered by `ui/palette.rs` tests) and 6, 7 (awareness
  only) needed no change.

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```
fmt clean (exit 0), clippy clean (exit 0), tests: `1669 passed; 0 failed; 6 ignored` in the lib, plus
3 + 3 + 2 + 7 + 16 passed in the integration suites (live/uat ignored).

The r2 change reaches the `ScriptSubject` request path, so the live SQL suite was run:

```
MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' \
REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' \
ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!' \
cargo test --test live -- --ignored --test-threads=1
```
→ `108 passed; 0 failed`. The release-only sort perf test was not touched and did not run in debug.

Commit (local, not pushed): `b2c84a5`.

## Left open

- `Store::touch_object` keeps its own clock: architecture.md fixes the signature
  (`touch_object(&self, key, schema, name)`, "…now"), so `now_ms` cannot be a parameter the way
  `history::record_query` takes it. The private `now_ms()` in `src/store/recents.rs` is the price of
  that fixed signature; the store test asserts `last_used > 1_000` rather than an exact time.
- `RecentObject` has no kind (fixed struct), so a recent **view** is drawn with the table glyph, as a
  starred table is. A `kind` column would be needed to split them.
- The touch needs the connection's `server_name`; a link still connecting has no context yet, so the
  first table opened during connect is not remembered.
- `recents_error` is its own status-line slot directly after `favorites_error` ("recent tables are not
  saved / not shown: …"), so a recents failure is not cleared by a successful star read.
- The `Recent` on/off entry of Preferences belongs to Y-29; clearing recents is out of scope.

KANBAN-DONE Y-27
