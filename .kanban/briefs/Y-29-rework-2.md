# Y-29 — Preferences menu: tree options and text size

You implement card Y-29 of the board in `.kanban/`. Read `.kanban/architecture.md` (section "Object tree
views" is binding: its signatures, names and order) and the card `.kanban/*/Y-29-*.md`. Nothing else on the
board concerns you.

## Goal
Owner: a `Preferences` menu next to `File`, holding `Table -> View options` and `Font -> Compact / Normal / Big`.

## Constraints
- One `Preferences` struct in `src/store/settings.rs` (architecture.md), read at start, written on change; the
  tree toggles feed `TreeCtx`. Y-25's context-menu `View options` stays and writes the same setting.
- Text size presets (theme.rs, one fn `apply_size(style, TextSize)`):
  Compact: body 12 px, monospace 12 px, item_spacing (6,3), indent 10; Normal: today's values; Big: body 15 px,
  monospace 15 px, today's spacing. Row heights already derive from the style (`tree_row_height`), so keep it so.
- Menu in `src/ui/app/view.rs` `show_menu`, using `radio_value` / `checkbox`; `All settings…` sets
  `settings_open`.

## Boundaries
`src/store/settings.rs`, `src/ui/theme.rs`, `src/ui/app/view.rs`, `src/ui/app.rs` (holding the preferences), `src/ui/tree.rs`,
`src/ui/explorer.rs`/`src/ui/conn_tree.rs` (reading the toggles), and their tests.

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
# Y-29 review — test-coverage (r1)

`cargo test -q` passes. Findings:

1. src/ui/app/tests/preferences.rs — no test switches `Sticky path` off through the Preferences menu. AC 3 names three switches; only Row counts and Recent are driven via the menu. The sticky-off test (src/ui/conn_tree.rs `switching_off_the_pinned_path_leaves_no_strip_over_the_list`) passes `sticky_path: false` straight into the tree. A broken menu-to-tree wiring (view.rs `sticky_path: preferences.sticky_path`, or the checkbox writing another field) goes unnoticed, and the pinned bar would stay on after the user switched it off.
2. src/ui/app/tests/preferences.rs — the restart test saves only Tree view and Text size. `sticky_path`, `row_counts` and `recent` are `true` both before and after, so equal-to-default passes even if `save_preferences` never persists them from the app. The store round-trip covers the store only, not the app's save path. Switch at least one flag off before the restart (e.g. Row counts) and assert it comes back off.
3. src/ui/app/tests/preferences.rs — the Preferences menu's own checked state is never asserted. Only the `View options` marks are checked. AC 2 says "both places show it checked"; nothing would fail if the menu showed `Grouped view` checked after choosing Filtered, or checkbox/radio states ignored the saved values (e.g. after a restart).
4. src/ui/app/tests/preferences.rs `the_text_size_menu…` — AC 4 asks for "Big makes body and monospace larger". Only a hard-coded tuple is checked: Normal is never asserted through the menu, so a Big-to-Normal return and the default look at startup have no app-level check. The values are also duplicated from `apply_size` and its unit test (`theme.rs`), so this test mostly restates the implementation. Assert relative ordering (Compact < Normal < Big) and a Big→Normal round trip.
5. src/ui/conn_tree.rs `a_long_list_reaches_its_last_row_under_every_text_preset` — the size is applied after `long_panel` has drawn its first frame; `scroll_down` redraws, so it probably works. But with 500 uniform rows it only proves the end is reachable, not that row height and virtualisation agree: a row-height mismatch of a few px still reaches the last row. Weak against the bug named in its own comment ("a gap under them"). Assert the last row sits at the panel bottom, with no gap.
6. src/ui/app/tests/preferences.rs `all_settings_in_the_menu_opens_the_settings_window` — AC 6 says "same window as the gear". The test only checks that a window titled "Settings" appears, and defers the gear to another suite. Add the gear click in the same test and compare, or drop the claim.
7. src/ui/app/tests/preferences.rs `under()` / `choose(…, TREE, ROW_COUNTS)` — the Recent switch is found by pixel pitch (`y(ROW_COUNTS) - y(STICKY_PATH)`) because the label collides with the tree's branch name. The test breaks on a layout change (a new entry between rows) and could click the wrong entry (e.g. `Recent` vs another row) without failing loudly. Weak but it does assert the effect.

Not findings: store defaults and round-trip, unknown-value fallback, shared `tree_view` key, and TreeView switching are well covered.



