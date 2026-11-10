# N-20 review — test-coverage, round 1

Scope: `git diff build...HEAD` (src/ui/app.rs only). `cargo fmt --check`, `clippy -D warnings`, `cargo test` green.
Method: mutants applied to a scratch copy of app.rs, then the full test suite run on each. "Survives" means every test still passes.

## Findings

- src/ui/app.rs:332: `ExplorerAction::Send(cmd)` → worker (AC4) has no test. The mutant `Send(_) => {}` survives the full suite. If this breaks, expanding any node past Databases (tables, columns) never queries, and the branch stays on "loading…".
- src/ui/app.rs:333: `ExplorerAction::InsertSql(sql)` → `editor.set_text` (AC4) has no test. The mutant `InsertSql(_) => {}` survives the full suite. If this breaks, the tree's "SELECT top" action does nothing.
- src/ui/app.rs:147 and :154: the two `explorer.reset()` calls (AC2) are not pinned one by one. Removing either one alone survives; only removing both fails `a_new_connection_starts_the_tree_over_and_a_disconnect_emptyies_it`. That test goes Connected → Disconnected → Connected, so the reset on Disconnected hides a missing reset on Connected, and the reset on Connected hides a missing one on Disconnected.
  - Fix: add a Connected → Connected case with no Disconnected between them. Expect a fresh `Databases` request and no stale names.
  - Fix: assert that a late `Explored` arriving after a Disconnected is not taken into the tree.
- src/ui/app.rs:140 / test at :1763: AC1 ("only events the explorer does not consume reach the session") is not checked. Removing `continue` survives, because `Session::apply` ignores `Explored`/`ExploreFailed` (session.rs:107). So the assertions `status == Idle` and `sets.is_empty()` in `an_explored_answer_fills_the_tree_and_leaves_the_session_alone` restate what the session already does and catch no bug in the app's routing.
  - Fix: drop those asserts, or replace them with a check that can fail, such as an event the explorer rejects (stale id) still reaching the session path.
- src/ui/app.rs:38: the AC3 history limit of 500 is unpinned. The mutant `HISTORY_LIMIT = 5` survives, because no test records more entries than the limit. Recording 501 entries and asserting that 500 are listed costs little.
- src/ui/app.rs:146, :153: `use_error` is cleared on `Connected` and `Disconnected`, but only the clear on `ContextChanged` is tested. The mutant that drops the clear on Connected survives. A red "cannot use …" from the previous connection would then stay on the status line after a reconnect.
- src/ui/app.rs:194, :216, :395, :213: four store-error paths are untested.
  - Untested: `history is not shown` (reload_history), `favorites are not shown` (reload_favorites) and `the query is not starred` (set_history_favorite). Each mutant that drops its message survives.
  - Untested: `favorites_error` being cleared on a successful reload.
  - `a_panel_that_cannot_reach_the_store_says_so_in_the_status_line` covers only the toggle-save and delete messages. The read failures are the ones a user would see on every database switch.
- src/ui/app.rs:347: the guard in `toggle_favorite` (no context, so no write) is untested. A mutant that panics there survives. This is low impact, but a star clicked before `ContextChanged` arrives is a reachable state.

Covered well (mutants fail as expected): the history reload for a new key on ContextChanged; the favorites reload on ContextChanged; ToggleFavorite writing under the server plus the tree's database, and the second toggle removing the star; history Load, Run, SetFavorite, Delete and FilterChanged, each with its reload; UseFailed shown in red; the panels' widths and their connection gating.

VERDICT: rework
KANBAN-DONE N-20
