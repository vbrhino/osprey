# Y-51 — Connection tree costs what is visible

You implement card Y-51 of the board in `.kanban/`. Read `.kanban/architecture.md` (section "Object tree
views" is binding: its signatures, names and order) and the card `.kanban/*/Y-51-*.md`. Nothing else on the
board concerns you.

## Goal
Finding 2 of `~/Agent/ce/mssql-ui/perf-round.md`: `src/ui/conn_tree.rs:135` `listed()` → `src/ui/profiles.rs` `grouped()` sorts and allocates per frame and lays out every row.

- Measure with `examples/perf_load.rs` (merged by Y-58; until then copy the scenario you need from the
  Y-48 worktree `~/Work/.worktrees/mssql-ui/Y-48/examples/perf_load.rs`). Release: `cargo run --release --example ...`.

## Boundaries
`src/ui/conn_tree.rs`, `src/ui/profiles.rs`, tests, the perf example.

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
# Y-51 review — test-coverage (r1)

Lib tests: 2008 pass.

Findings:

- src/ui/conn_tree.rs `show_members` — the "whole row" branch (`open` / `failed` rows drawn outside the fixed-height run, runs split around them) has no test. Both viewport tests use 1 000 plain profiles with no link and no failure. A bug there (wrong run end, dropped space, an open connection in the middle of a long folder skipped or drawn twice, a failed message lost for a skipped row) passes every test. Needs: long folder with one open link and one `failed` entry mid-list, scrolled to it; assert the row, its tree/message is painted and the last profile is still reachable.
- src/ui/conn_tree.rs ~l.1647-1670 (`a_folder_longer_than_the_panel…`) — only top and bottom of the list are checked. Nothing scrolls to the middle: the `above`/skipped-space arithmetic (`space + row <= above`) is only exercised at scroll 0 and at the end. An off-by-one-row drift (spacer too small/large) would still show "Seed 0999" at the end. Assert a mid-scroll frame paints the expected row range (name at the viewport, neighbours present, no gap).
- src/ui/conn_tree.rs same test — the assertion `drawn.texts().contains("Seed 0000") && !…"Seed 0999"` is duplicated verbatim (two blocks, one before and one after `laid_out`). Second one catches nothing the first doesn't; drop it.
- src/ui/conn_tree.rs same test — "lays out" bound `laid_out < 400` / `rows < 40` is loose and unrelated to viewport height (400×600?); a regression to laying out ~35 rows × 10 widgets would pass. Tighten relative to the panel height / row height, or compare against a short list.
- Acceptance "perf: idle frame with 1 000 profiles p95 ≤ 1 ms" — no test or bench enforces it (only the structural proxy above). Acceptable if verified manually, but nothing guards a regression; at minimum record the measurement.
- src/ui/conn_tree.rs `Listing::refresh` — key includes `count`, but no test changes the profile count with the same revision and filter, nor changes revision without changing anything else. The counter test bumps revision on an edited profile only, so `count` guard is untested (harmless but untested; either test or drop it).
- Multiple folders in the viewport path (folder headers between long runs; `view`/cursor per folder) — the virtualisation tests use one folder only.

Not findings: counter test (10 idle frames → 1 build, filter → +1, edit → +1) is sound; app-level `the_tree_lists_the_profiles_the_store_holds_now` would fail without the revision bump in `reload_profiles` (only writer of `app.profiles`); filter/folder/no-id tests were rewritten onto painted output and still assert order.




