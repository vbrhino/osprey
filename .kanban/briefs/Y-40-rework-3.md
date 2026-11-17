# Y-40 — One value view: JSON tree, dates from epoch, hex, text

You implement card Y-40 of the board in `.kanban/`. Read `.kanban/architecture.md` (section "Object tree
views" is binding: its signatures, names and order) and the card `.kanban/*/Y-40-*.md`. Nothing else on the
board concerns you.

## Goal
RX2 plus the value pane of R:A: a shared value view that ES (Y-45) and Pulsar (Y-35) reuse.

## Constraints
- `serde_json` (pinned) for parsing; the tree is drawn with `egui::CollapsingHeader` ids salted by path; arrays over 1 000 items draw the first 1 000 and a count.
- Dates in the local time zone with `chrono`, format `YYYY-MM-DD HH:MM:SS`.

- Live Redis: `REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!'`
  (`tests/live_redis.rs`, `--ignored`). Fixture keys `shop:*` from `examples/seed_fixtures.rs`.

## Boundaries
New `src/ui/value_view.rs`, `src/ui/app/view.rs`, `src/ui/grid.rs` (display of a cell only), `src/store/settings.rs`, tests.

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
# Y-40 review — architecture (r2)

Only commit since r1: dd5981e (view.rs, value_pane tests: pane reads the row in grid order). `grid.rs` and `value_view.rs` are unchanged since r1.

- src/ui/grid.rs:162-170, 497-510 — NOT fixed. `shown_text` still runs `compact_json` (parse + re-serialise of multi-line cells) and `moment_text` (parse + date allocation) on every visible cell every frame; canonical fast path still gone. Breaks "formatting never per frame" and the performance rules.
- src/ui/value_view.rs:131-139 — NOT fixed. `cached` still keeps every selected cell's value, never evicted.
- src/ui/value_view.rs:236-251 — NOT fixed. Objects still uncapped in `show_json`.
- dd5981e itself: no new defect seen.




### code-guidelines
# Y-40 review — code-guidelines r2

Only commit since r1: dd5981e (value pane row order; `view.rs`, tests). No r1 finding was touched.

## Not fixed
- src/ui/grid.rs:497-510 — `show_grid` cell arm still runs `shown_text` (→ `compact_json`) and `moment_text` every frame per visible cell; `is_canonical` shortcut not restored, no cache.
- src/ui/grid.rs:656-660 — `draw_cell_text` still builds `shown.to_owned()` / `format!` for `on_hover_text` every frame per cell.
- src/ui/grid.rs:497-499 — stale comment ("no cell is rebuilt and no `Cow` …") unchanged.
- src/ui/value_view.rs:163 — `Entry::holds` still compares up to 1 MiB per frame.
- src/ui/value_view.rs — objects' fields still uncapped (only `MAX_ARRAY_ITEMS`).
- src/ui/value_view.rs:78-79 — `let mut json/moment` if-let chain unchanged.




### test-coverage
# Y-40 review — test-coverage, round 2

Only commit since r1: dd5981e (value pane reads the row behind the sort order). It adds
`the_pane_reads_the_row_behind_the_order_the_grid_draws_in` and touches `view.rs`.
`src/ui/value_view.rs`, `src/ui/grid.rs`, `src/store/settings.rs` and the other tests in
`src/ui/app/tests/value_pane.rs` are unchanged since r1. The new test is sound and introduces no defect.

## r1 findings still open

1. value_view.rs `a_cell_shown_over_ten_frames_is_read_once` — still builds a >1 MiB document, so the kind is `Text`; the cached JSON tree is not exercised. Unfixed.
2. value_pane.rs `the_pane_starts_at_the_stored_width_and_saves_it_only_when_it_moves` — still never drags; the store is seeded with 500 and read back as 500. Unfixed.
3. `cut` — no multi-byte-straddle test. Unfixed.
4. `cached` / `Entry::holds` — no same-id/different-bytes test. Unfixed.
5. `Copy` button — untested. Unfixed.
6. "no cell picked" state and no pane on non-key tabs — untested. Unfixed.
7. `document` non-documents (`[oops`, `{`, `"x"`, leading whitespace) — untested. Unfixed.
8-11. (range edges, hex line 2/padding, grid compact-JSON width, settings fallback/clamp) — unchanged; low priority.

Findings 1 and 2 are real defects of the facet (tests that do not test their acceptance criterion).




