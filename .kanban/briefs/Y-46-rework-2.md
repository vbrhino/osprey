# Y-46 — Elasticsearch view kept per index

You implement card Y-46 of the board in `.kanban/`. Read `.kanban/architecture.md` (section "Object tree
views" is binding: its signatures, names and order) and the card `.kanban/*/Y-46-*.md`. Nothing else on the
board concerns you.

## Goal
SX3.

- Live Elasticsearch: `ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!'`; fixture
  index `shop-orders-2026` (20 000 orders, `lines` nested `sku`/`qty`).

## Boundaries
`src/store/*`, `src/es/index_query.rs`, `src/ui/app/*`, tests.

## Standards
- Every test catches a plausible bug; name it in one comment line above the test. No test for coverage only,
  no two tests for the same bug, never test a private helper directly.
- One-line `///` doc on every new item, saying what it is, not what it was.
- `cargo fmt`, clippy `-D warnings`; no `unwrap()` outside tests.
- Row heights stay fixed (`tree_row_height` / `branch_row_height`): `show_rows` virtualises on them.

## Verification
`cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`, plus the live SQL suite when
the card touches a query (`--test live -- --ignored --test-threads=1`, prefix in the working rules). The
release-only sort perf test may fail in debug; say so, do not touch it.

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

### architecture
# Y-46 review — architecture, round 1

Clippy `-D warnings` clean. Store/migration/signature shape matches the card; no Cargo.toml/lib.rs change.

## Findings

1. src/ui/app/views.rs:~190 (`save_index_views_when_due`) — not a debounce, a periodic flush. `written` is reset every second regardless of pending; a change after >1 s idle is written on the next frame, and the doc ("hiding three fields in a row gets one write") is wrong: the first hide writes at once, later ones follow. Card says "debounced 1 s". Fix: stamp the time of the last change in `mark_index_view`, write when `now - last_change >= SAVED_AFTER`.
2. src/ui/app.rs:989 (`on_exit`) — pending index views are not flushed (`save_tabs` is). A change made <1 s before closing the window is lost; same for closing the tab (pending is keyed per index so it survives, but the window close drops it). Flush `pending` in `on_exit`.
3. src/ui/app/search.rs:111 `active_types` vs src/ui/app/views.rs:424 `index_types` — the same "view types + tree listing + own listing" merge written twice, with different precedence (search.rs: own listing only when tree has none; views.rs: own overrides tree). Over-duplication and a latent inconsistency; one helper should serve both.
4. src/ui/app/views.rs `IndexViews.layout/types` — entries by tab id are never removed when a tab closes (only on Reset). Small leak; also stale if a tab id is reused after restore. Drop them where tabs close.
5. src/ui/app/views.rs `load_index_view` — `saved`/`types` for the view are set only when a view exists, but `Layout` is cloned from the view twice (view kept in `saved` plus layout/types copies): three copies of the same state (`layout`, `types`, `saved`, `pending`). Acceptable, but `Layout` + `IndexView.columns/hidden` duplicate the same two fields; consider IndexView holding `Layout`-like data once.

## Notes (no action)
- Store → `es::index_query::IndexView` dependency is the only store→es edge (other store modules use conn/engine/model); acceptable but keeps `IndexView` JSON hand-rolled with `Value`; fine without serde derive.
- Store write runs on the UI thread, like `save_tabs`; small single-row upsert, consistent with existing practice.




