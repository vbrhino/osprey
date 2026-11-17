# Y-55 — implement r1

Branch `kanban/Y-55`, commit `1f55073` ("Y-55: the store bounds its recent objects and prunes old index
views at start"). Worktree `/Users/rhino/Work/.worktrees/mssql-ui/Y-55`, own `target/`.

## What changed

| File | Change |
|---|---|
| `src/store/recents.rs` | `pub const RECENT_ROWS_PER_SERVER: usize = 500`. `touch_object` now runs in one `unchecked_transaction` (the store's existing pattern, as in `tabs.rs`/`ai.rs`/`settings.rs`): the upsert, then `DELETE … WHERE server_name = ? AND rowid NOT IN (SELECT rowid … ORDER BY last_used DESC, rowid DESC LIMIT 500)` — the oldest `last_used` rows of that server go, in the same transaction as the touch. Test: 600 touches on one server leave 500 rows (`T100`…`T599`, the newest), another server's rows untouched. |
| `src/store/views.rs` | `pub const INDEX_VIEW_RETENTION_DAYS: u32 = 180` and `impl Store { pub fn prune_index_views(&self, now_ms: i64) -> Result<usize, StoreError> }` — `DELETE FROM index_views WHERE updated_at < now_ms - 180 days`, returns how many went. Test: a view left 181 days ago is gone, one left 179 days ago and a fresh one stay; the next prune finds nothing. |
| `src/ui/app.rs` | Startup housekeeping: `fn prune_store(store: &Store) -> Vec<String>` prunes history **and** index views, returning one message per table the store refused; `with_worker` prints each with `eprintln!` and goes on. Replaces the old `let _ = store.prune_history(now_ms())`, which also swallowed the failure. |
| `src/ui/app/tests/housekeeping.rs` (new, `mod housekeeping;` in `tests/mod.rs`) | A store whose `BEFORE DELETE` trigger refuses the view prune: `prune_store` says so once ("index views not pruned: …"), still prunes the history, and `App::with_worker` still starts with its store. |

No migration, no schema change, no `Cargo.toml` change. `recent_objects` reads are unchanged (still
`limit` per database); the bound is on the table.

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```

- `cargo fmt --check` — clean.
- `cargo clippy --all-targets -- -D warnings` — clean.
- `cargo test -q` — **2025 passed, 0 failed, 6 ignored** (lib); every integration/example suite green
  (3, 1, 4, 2, 7, 16, 6 passed; live/live_redis/live_es/uat/pulsar suites ignored). No release-only sort
  perf test failed: the perf examples report and never gate, so nothing to leave broken.

Live SQL suite (the card changes store SQL only, SQLite; run anyway since the servers were up):

```
MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' \
REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' \
ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!' \
cargo test --test live -- --ignored --test-threads=1
```

→ **108 passed, 0 failed** in 96.7 s.

Measurement (`examples/perf_load.rs` is merged in this worktree, so no copy from Y-48 was needed):

```
PERF_ONLY=startup_1k_100k cargo run --release --example perf_load
```

→ `store_open_ms 0.27`, `app_build_ms 8.92` (both prunes inside it), `first_frame_ms 0.17`,
idle frame median 0.15 / p95 0.16 / max 0.21, `store_kib 15448`. Against the round's baseline
(store open 0.28–0.32, app build 22.5–24.2, first frame 3.75, idle p95 3.75–3.85) startup is unchanged
or better — the extra `index_views` DELETE costs nothing measurable on an empty table.

The bound itself is what the store tests pin: 600 touches → 500 rows, so the table cannot grow past
500 rows per server however long the user works.

## Left open

- The recents bound is **per server** (card wording). A server with many databases can therefore push
  one database's recents out with another database's fresher ones; the tree's own limit is 10 per
  database (`RECENT_LIMIT`). Deliberate per the card, worth an owner nod if they want it per database.
- No index on `recent_objects (server_name, last_used)`. With the bound in force the prune scans ≤ 501
  rows per server, so it is not worth a migration; a store that grew unbounded before this card pays
  one scan on its first touch.
- `index_views` rows for indexes that were deleted but are still opened recently keep their row until
  180 days pass without a save — the card chose the retention window over "drop when the index is gone".
- Architecture `.kanban/architecture.md` not touched (its "Local store" table does not mention the
  bounds); overseer territory.

KANBAN-DONE Y-55
