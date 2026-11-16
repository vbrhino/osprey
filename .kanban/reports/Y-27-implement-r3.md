# Y-27 — implement report (r3)

Round 3 answers the architecture re-review (r2), whose only open item was a defect my r2 change
introduced.

## What changed

- `src/ui/explorer.rs` `age_text` — restored the clamp: `now_ms.saturating_sub(then_ms).max(0) / DAY_MS`.
  My r2 note claimed `saturating_sub` clamps a negative difference; it only guards overflow, so a
  `last_used` more than a day ahead of this machine's clock divided to a negative day count and the
  row printed e.g. `-2 d`, against the doc's "a store clock ahead of this one reads as `today`".
  `saturating_sub` stays for the overflow case, `.max(0)` for the skew.
- `src/ui/app/tests/recents.rs` `the_age_of_a_recent_row_counts_whole_days` — one more seeded row,
  `Far from the future` at `now + 3 * DAY`, expected `today`. It failed before the fix
  (`left: "-2 d"`) and passes after; the existing `From the future` row at `now + DAY` never caught it,
  because truncating `-1 d` to 0 already read as `today`.

Nothing else from the r2 review needed work: the "Script as" touch was accepted as fixed, and the
palette `sync_active_tab` item was called taste, not a defect (r2 already reads the profile id from
the tab instead).

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```
fmt exit 0, clippy exit 0, tests: `1669 passed; 0 failed; 6 ignored` in the lib plus 3 + 3 + 2 + 7 + 16
passed in the integration suites (live/uat ignored).

Live SQL suite, run again although r3 touches no query:

```
MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' \
REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' \
ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!' \
cargo test --test live -- --ignored --test-threads=1
```
→ `108 passed; 0 failed`. The release-only sort perf test was not touched and did not run in debug.

Commit (local, not pushed): `e20affe`.

## Left open

Unchanged from r2, none of them defects:

- `Store::touch_object` keeps its own clock — architecture.md fixes the signature
  (`touch_object(&self, key, schema, name)`, "…now"), so `now_ms` cannot be a parameter as it is for
  `history::record_query`; the store test therefore asserts `last_used > 1_000`, not an exact time.
- `RecentObject` has no kind (fixed struct), so a recent **view** carries the table glyph, as a starred
  table does; splitting them needs a `kind` column.
- The touch needs the connection's `server_name`: a link still connecting has no context yet, so the
  first table opened during connect is not remembered.
- `recents_error` is its own status-line slot right after `favorites_error`, so a recents failure is
  not cleared by a successful star read.
- The `Recent` on/off entry of Preferences belongs to Y-29; clearing recents is out of scope.

KANBAN-DONE Y-27
