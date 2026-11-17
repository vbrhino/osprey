# Y-55 — Bound the store's side tables

You implement card Y-55 of the board in `.kanban/`. Read `.kanban/architecture.md` (section "Object tree
views" is binding: its signatures, names and order) and the card `.kanban/*/Y-55-*.md`. Nothing else on the
board concerns you.

## Goal
Finding 6 of `~/Agent/ce/mssql-ui/perf-round.md`: `src/store/recents.rs:56`, `src/store/views.rs:39`.

- Measure with `examples/perf_load.rs` (merged by Y-58; until then copy the scenario you need from the
  Y-48 worktree `~/Work/.worktrees/mssql-ui/Y-48/examples/perf_load.rs`). Release: `cargo run --release --example ...`.

## Boundaries
`src/store/*`, `src/ui/app.rs` (startup call only), tests.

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

### test-coverage
# Y-55 review — test-coverage (r1)

Tests run: `cargo test -q` passes.

## Findings

1. src/store/recents.rs:241-288 — the "another server untouched" check cannot fail. The other server's rows are seeded AFTER the 600 touches, so no prune ever runs while they exist. Dropping `server_name = ?` from the DELETE or its subquery still passes. Seed the other server first, with a `last_used` older than every touch, then touch.
2. src/store/recents.rs:241-288 — `last_used` ordering is not exercised. All 600 touches share about the same `now_ms()`, so survivors are decided by the `rowid DESC` tiebreak. `ORDER BY rowid DESC` alone, or `last_used ASC`, may also pass. Seed rows with explicit, out-of-rowid-order `last_used` values near the cap (an old row inserted last must be evicted) and assert which ones survive.
3. src/store/recents.rs — no test that re-touching an existing object at the cap evicts nothing and bumps its recency. This is the upsert path, where the row count does not grow. A bug that prunes on every touch, or ignores `ON CONFLICT`, goes unseen. Also untested: a touch on a server under the cap deletes nothing.
4. src/store/views.rs:217-265 — there is no test at the exact cutoff (`updated_at == now - 180d`, kept by `<`). The 181 and 179 day cases leave `<` vs `<=` unpinned. This is minor.
5. src/ui/app/tests/housekeeping.rs:49-52 — `app.store.is_some()` catches nothing: `prune_store` returns a `Vec` and cannot abort startup. The `eprintln!` loop in `App::new` (app.rs:503) is not asserted: the criterion "logged" rests on the returned strings only. The reverse case, a history failure still pruning views, is also untested. The two-element array is built eagerly, so this is low risk.

## Criteria map

- 600 touches leave 500, the newest: covered. Other-server isolation: weak (finding 1).
- View older than 180 days gone, fresh one stays: covered.
- Prune failure logged, startup continues: partly covered (`prune_store` reports the failure and continues; the log call is not asserted).




