# Y-22 — Tab bar in three rows: folder, environment, tabs

You implement card Y-22 of the board in `.kanban/`. Read `.kanban/architecture.md` (section "Tab bar" is
yours; its signatures are binding) and the card `.kanban/*/Y-22-*.md`. Nothing else on the board concerns you.

## Goal
Owner: every connection's tabs sit in one flat strip; they want it "tree-based" in three layers,
`<Folder> <Omgeving> <bestaande tabs>`, and a clearer sign of the environment they are working in.

## Constraints
- `Tabs` keeps one flat `Vec<Tab>` with its indices, `active`, `running`, `close`, `select`: grouping is a
  view only. Row 3 lists the tabs of the chosen group in their vector order and acts on their real indices.
- `show_bar` takes, instead of `color_of`, `owner_of: impl Fn(Option<i64>) -> Option<TabOwner>` (architecture
  .md). `src/ui/app/panels.rs` builds it from `self.profiles` (folder, environment, `profile_color`, kind, name).
- The chosen folder and environment are those of the shown tab (`active`); there is no separate selection
  state. Remember per `(folder, Option<Environment>)` the last shown tab id (`Tab` ids, not indices: indices
  shift on close) in a `HashMap` on `Tabs`, session only.
- Row 1: folder names as `selectable_label`s, ordered like the connection tree, `No connection` last (only
  when an unbound tab exists). Row 2: one `theme::pill` per environment present in that folder, ordered
  `Environment::ALL`, label `Environment::label()`; the shown one filled stronger (selected), others as now.
  No row 2 for `No connection`. Row 3: today's tab strip, filtered, plus `+`.
- `+` and Ctrl+T keep `Tabs::add` (binds to the shown tab's connection), so a new tab lands in the shown group.
- Band: a strip under row 3, full panel width, 3 px plus the label `ENVIRONMENT · profile name` in small
  strong text, filled with `environment_color(env)`; text colour picked for contrast (`theme` has a light
  text constant). Not drawn for an unbound tab.
- Kind glyph per tab: the Y-19 kind → glyph map. If Y-19 left it private in conn_tree.rs, move it to a
  `pub fn kind_icon(kind: Kind) -> &'static str` in `src/ui/icons.rs` and use it from both.
- Row heights stay fixed (no wrapping): a row wider than the panel scrolls horizontally
  (`ScrollArea::horizontal`), as the strip would today.

## Boundaries
`src/ui/tabs.rs`, `src/ui/app/panels.rs` (the call), `src/ui/icons.rs` and `src/ui/conn_tree.rs` only for the
kind map move, and their tests.

## Standards
- Every test catches a plausible bug; name it in one comment line above the test. No test for coverage only,
  no two tests for the same bug, never test a private helper directly.
- One-line `///` doc on every new item, saying what it is, not what it was.
- `cargo fmt`, clippy `-D warnings`; no `unwrap()` outside tests.

## Verification
`cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q` and the UAT suite
(`--test uat -- --ignored --test-threads=1`, prefix in the working rules). The release-only sort perf test may
fail in debug; say so, do not touch it.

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
# Y-22 review — test-coverage, round 1

Tests run: `cargo test -q` green.

## Findings

1. src/ui/tabs.rs (tests, `the_rows_list_the_folders_and_environments_of_the_shown_tab_and_only_its_tabs`) — row 2 is never checked to hold only the shown folder's environments. Fixture has A{Test,Prod} and B{Test}: the `other.folder == owner.folder` filter in `show_bar` can be dropped and every assertion still passes (B/Test is also in A). Needs a fixture where another folder holds an environment the shown folder lacks (e.g. B/Staging) and an assertion that its pill is absent. Matters: AC "row 2 shows the pills of folder A".
2. src/ui/tabs.rs — closing the last tab of a *folder* (AC 6, second half) is untested; only the environment case is. A bug that leaves the folder pill, or leaves the bar on the closed tab's group, passes.
3. src/ui/tabs.rs — remembered tab after the remembered tab closes: `shown_in` holds a stale id; `tab_in` must fall back to the group's first tab. No test closes a remembered tab and then clicks back to the group. Plausible bug: click does nothing or selects a wrong tab.
4. src/ui/tabs.rs — `clicking_a_folder_...` only checks folders with a single environment. A folder click on A (Prod + Test tabs) must come back to the last shown tab of A across environments (`(folder, None)` entry). Not covered; the `(chosen.0, None)` insert could be removed unnoticed.
5. src/ui/tabs.rs — AC 3 "unbound tab shows no environment row" is asserted by text absence of `prod`/`tst` only; a tab titled differently is fine, but the test would also pass if the row exists with no pills. Weak, low priority.
6. src/ui/tabs.rs — `the_band_under_the_bar_...` and `the_bar_names_the_environment_...` (app test) overlap on band colour + name. The app test adds the panel-width check; the tabs-level width assertion `> 700.0` duplicates it. Minor duplication.
7. src/ui/tabs.rs — `a_tab_of_a_profile_without_a_folder_groups_under_no_folder` asserts `(no folder)` is drawn but not that it is the same string the connection tree uses; the two constants (`NO_FOLDER` here, tree's literal) can drift. Share the constant or assert against the tree's.
8. src/ui/tabs.rs — AC 1 asserts row 1 with a tab of A shown; no test with the unbound tab shown asserts `No connection` pill is selected / other folders still listed.

## Covered
Row grouping and order, folder click remember/first, environment pill remember/first, kind glyph, no-folder, env-pill removal on close, band colour/name/none for unbound, dot colours, pill_selected styling, UAT helper.




