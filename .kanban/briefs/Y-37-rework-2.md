# Y-37 — Generated tabs fold their console to one line

You implement card Y-37 of the board in `.kanban/`. Read `.kanban/architecture.md` (section "Object tree
views" is binding: its signatures, names and order) and the card `.kanban/*/Y-37-*.md`. Nothing else on the
board concerns you.

## Goal
First step of the middle-panel redesign: generated Redis/ES tabs stop spending a third of the height on the console.

## Constraints
- One function draws the strip (`ui::console_strip` or in `ui/app/view.rs`), used by every generated tab kind.
- The strip is a button with an accessible name `console` (UAT clicks by label).

## Boundaries
`src/ui/app/view.rs`, `src/ui/tabs.rs`, a new small `src/ui/console_strip.rs` if it helps, tests.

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
# Y-37 review — test-coverage (r1)

Ran `cargo test --lib console_strip`: 6 pass.

## Findings

1. src/ui/app/tests/console_strip.rs:75 — AC1 "the grid starts directly below it" has no test. `a_key_tab_draws_one_strip_and_no_editor` checks strip text and no editor, never the grid's position. A leftover empty panel or gap between strip and grid would pass. Assert the results/grid top sits at the strip's bottom (or within a margin).
2. src/ui/app/tests/console_strip.rs:100 — AC2 typing is tested only on the index tab (`typing_in_an_unfolded_index_tab…`). The key tab is only clicked, never typed into. `sync_table` frees only Index and Table tabs, so a typed key tab stays `Key` with `console_folded=false`. Nothing pins what typing does there: free tab, per the card, or an open editor. Add a key-tab typing test; a Key edit that refolds or loses the buffer would go unnoticed.
3. src/ui/tabs.rs:152 — no test for "fold state is per tab". Missing cases: unfold tab A, switch to B (a fresh key tab folded) and back (A still unfolded); a second generated tab opens folded while the first is unfolded. A global flag instead of a per-tab one would pass every current test.
4. src/ui/tabs.rs:152 — `folds_console` gets no direct test. Its `matches!(source …)` guard, "a free tab never folds whatever the flag says", is reached only through the index typing test. No test has a Free tab with `console_folded = true`. Since `sync_table` turns Index into Free without clearing the flag, removing the guard would still pass if the index test only asserted on `index().is_none()`. It does also assert no `CONSOLE` label, so it is partly covered; the Key→Free path has none.
5. src/ui/app/tests/console_strip.rs:121 — the index test never exercises an index tab after Apply or a filter change. The UAT clicks Apply and then expects the strip to still be there (`tests/uat/es.rs`), but no kittest checks that regenerating the request keeps the tab folded or an unfolded tab unfolded. A re-open of the same index while unfolded is also unchecked.
6. src/ui/app/tests/console_strip.rs:99 — `clicking_the_strip_unfolds_the_editor` asserts `tabs.active().editor.text`, which is state, not what the editor shows. AC2 says "shows the editor with the full text". Assert the editor node's value (as the index test does for labels), and use a multiline index request so that "full text" differs from the strip's first line.
7. src/ui/app/tests/console_strip.rs:52 — the `console()` helper calls `show_console` with no harness. The long-command test then checks painted text with ad hoc width assumptions (`starts_with("HGETALL shop:cust")`). It is brittle against font or width changes but still catches a missing elide; low priority.

No test covers the `THREE-line`/empty-command edge (`lines().next().unwrap_or_default()` on an empty buffer). Low.




