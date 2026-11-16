# Y-27 — Recent tables per database

You implement card Y-27 of the board in `.kanban/`. Read `.kanban/architecture.md` (section "Object tree
views" is binding: its signatures, names and order) and the card `.kanban/*/Y-27-*.md`. Nothing else on the
board concerns you.

## Goal
Render E3: the tables the user opened last, per database, one click away.

## Constraints
- Migration 9 and the API in architecture.md "Object tree views"; keyed like `favorite_tables` (server name +
  database). Load into `Link::recents` the way `reload_favorites` loads stars; reload after each touch.
- Touch on: `open_table_tab`, Y-23's `NewQuery` for a table, palette Enter on a table or view. One place in
  `src/ui/app/` does the touch; call it from those three.
- Age text from `last_used` (unix ms) against now: `today`, `yesterday`, `N d`, weak, right-aligned.

## Boundaries
`src/store/db.rs` (migration), a new `src/store/recents.rs` (or next to favorites.rs), `src/ui/link.rs`,
`src/ui/tree.rs`, `src/ui/explorer.rs`, `src/ui/app/panels.rs`, `src/ui/app/*` where tables open, and their tests.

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


## Rework round 3: fix these review findings (your code is on this branch)

### architecture
# Y-27 review — architecture (r2, re-review)

fmt, clippy -D warnings, tests (1669) green.

## r1 findings
1. "Script as" not touching — FIXED. `show_script` touches on `ScriptSubject::Table` only, routines skipped, touch after the script succeeded. Tests added in tests/recents.rs.
2. `sync_active_tab()` side effect on palette path — left as is (flagged as taste in r1, consistent with the `Definition` arm); not a defect.

## New defect from the fix
- src/ui/explorer.rs:~1366 `age_text` — the commit removed `.max(0)`, but the doc says "a store clock ahead of this one reads as `today`". `saturating_sub` does not clamp negatives: if `then_ms` is ≥ 2 days ahead of `now_ms`, `days` is negative and the arm `days => format!("{days} d")` prints e.g. `-2 d`. (Under one day ahead, integer division truncates to 0 → `today`, so only the multi-day skew breaks.) Doc and behaviour disagree. Fix: restore `.max(0)` (or `days if days <= 0`), and add a test for a then-moment 3 days ahead.

Other r2 changes (shared `DAY_MS` via `pub(crate)` in ui/history.rs, `Cow` return, `clone` removal in `touch_recent`, tie-break test) are fine; the one-line visibility change in history.rs is a reuse, not scope creep.



