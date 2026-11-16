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


## Rework round 2: fix these review findings (your code is on this branch)

### architecture
# Y-27 review — architecture (r1)

Checked: `git diff build...HEAD`, `.kanban/architecture.md` (Recent/migration 9 sections), fmt/clippy/test all green.
Signatures of `RecentObject`, `Store::recent_objects`, `Store::touch_object` and migration 9 SQL match architecture.md exactly. No new modules beyond `store/recents.rs`; `store/mod.rs` adds only `pub mod recents`. No threading change (store calls on UI thread like favourites; DB thread untouched).

## Findings

1. src/ui/app/panels.rs:~203,~548 (`ScriptAs` → `request_script`/`show_script`) — "Script as" never touches the table. The card scope lists "a table or view opened (rows, New query, Script as, palette Enter)". Only three of the four paths touch. Fix: in `show_script`, on `Ok` with `ScriptSubject::Table { .. }` call `touch_recent` (the subject distinguishes routines, which are out of scope, so no kind leak into the action). Needs a test beside the three in tests/recents.rs. The ACs name only three paths, so this is a scope-vs-AC gap, but the scope line is explicit.

2. src/ui/app.rs:~669 — palette `SelectTop` now calls `sync_active_tab()` only to learn the profile id; this mutates `self.active` as a side effect that this arm did not do before (the `Definition` arm does the same, so it is consistent, but it is a behaviour change on the palette path). Low risk; use `self.tabs.active().profile_id` if you want the touch to be side-effect free. Taste, not a defect.

3. src/ui/app/panels.rs:~113,~138 — new fns lack the blank line between items used elsewhere in the file? (rustfmt passes; the file already packs methods tight.) Not a finding; ignore.

No over-engineering found: `RECENT_LIMIT`, `DAY_MS`, `age_text`, `show_recent_row` are each used once and small; `now_ms` is threaded via `TreeLook`/`TreeCtx`/`Frame` (3 hops) rather than read in the explorer, which keeps the explorer pure and testable — acceptable.



