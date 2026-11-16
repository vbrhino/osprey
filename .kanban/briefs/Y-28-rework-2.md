# Y-28 — Ctrl+P: show the object in the tree; one kind glyph map

You implement card Y-28 of the board in `.kanban/`. Read `.kanban/architecture.md` (section "Object tree
views" is binding: its signatures, names and order) and the card `.kanban/*/Y-28-*.md`. Nothing else on the
board concerns you.

## Goal
Consensus of the tree review: the palette already finds any object; it must also show it in the tree. And the
palette uses `LIST`/`PLAY` for view/procedure while the tree uses `EYE`/`TERMINAL`: one map.

## Constraints
- Make Y-20's `mark(kind)` the single `pub(crate)` map (explorer.rs) and use it in `src/ui/palette.rs`.
- Reveal: `ExplorerAction`-free; the app calls `Explorer::reveal(database, schema, kind, name)` which stores the
  wish; the next frames open the `CollapsingState`s, compute the row's offset from the fixed row heights and
  `scroll_to_rect`, then paint a fading highlight.

## Boundaries
`src/ui/palette.rs`, `src/ui/explorer.rs`, `src/ui/app/*` palette handling, and their tests.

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
# Y-28 review — test-coverage (r1)

`cargo test -q` passes (checked; fmt/clippy not run).

Findings:

- src/ui/app/tests/tree.rs:744 — AC1 asks for a kittest that presses Alt+Enter on the palette. The app test calls `apply_palette_action(PaletteAction::Reveal{..})` directly. No test goes from the Alt+Enter key to the palette closing to `Reveal` reaching the explorer. A broken Alt+Enter wiring in `Palette::show`/`draw_*` would pass every test, and so would the `request_repaint` in `show_palette` being removed. Fix: drive the open palette with Alt+Enter on `pay.PayRun` and assert the palette closed and the row is on screen.
- src/ui/palette.rs:421 — Nothing asserts that the palette closes after Alt+Enter. `alt_enter_asks_to_show_the_object_in_the_tree` only checks the returned action. Adding `Reveal` to `keeps_palette` would leave the palette open, and no test would fail. AC1 names "the palette closes" explicitly.
- src/ui/app/tests/tree.rs:744 — The app-level test never asserts the highlight (the lit band), only that `t059` is on screen. Lit is covered only in explorer.rs, so the app→explorer path for highlight is unchecked. The AC says "on screen and highlighted". The test also uses `Sales`/`t059`, not `pay.PayRun`, and does not assert that the database and `pay` are open beyond the row appearing. This is acceptable as an indirect check, but weak.
- src/ui/explorer.rs:4838 — The chip test covers the filtered view with `View` only. It does not cover the AC's `Tables` chip of `pay`. The grouped branch of `light_revealed_kind` (`frame.kinds[at] = true`) has no test: revealing a view in the grouped view with the Views chip off is untested.
- src/ui/explorer.rs:1037 — The `Hidden (n)` group's forced open (`reveals_group` on the hidden group) is untested. Only the `Other schemas` group has a test. The two branches are separate code, so a regression in one passes.
- src/ui/explorer.rs:748 — The "scroll once, then the user owns the branch" rule (`scrolled`) is untested. A regression that re-forces the branch open or re-scrolls every frame is not caught. The same goes for "a row the list does not hold spends the wish" (`reveal = None`, and `Explorer::reset` clearing it).
- src/ui/app.rs:710 — The early-return paths of `Reveal` (no active tab, no current database, no explorer) are untested. Low risk.

The glyph/colour test (`a_row_draws_the_glyph_and_the_colour_the_tree_gives_its_kind`) and the hint-line test do catch real regressions. The fade test checks only the end state. That is fine.




