# N-20 — App: explorer and history panels

You implement card N-20 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/N-20-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Wire `Explorer` and `HistoryPanel` into `src/ui/app.rs` as in `.kanban/architecture.md` (**Window layout**).

## Constraints
- App state gains `explorer: Explorer`, `history: HistoryPanel`, `favorites: BTreeMap<String, Vec<TableRef>>`.
- Store errors from these actions go to the status line; they never panic.
- Panels are added in the order egui needs: top bar, bottom status, left, right, then the central editor +
  results.
- Tests on test channels with an in-memory store: an `Explored` for a pending request is consumed by the
  explorer and does not touch the session; `ContextChanged` reloads history for the new key; a
  `ToggleFavorite` action stores the favorite under the current server.

## Pointers
- `src/ui/app.rs`, `src/ui/explorer.rs`, `src/ui/history.rs`, `src/store/*.rs`.

## Boundaries
Only `src/ui/app.rs`.

## Acceptance criteria
- [ ] events go to `explorer.apply` first; only events it does not consume reach the session
- [ ] on `Connected`: `explorer.reset()` and the `Databases` request is sent; on `Disconnected`: `reset()`
- [ ] on `ContextChanged`: the history panel reloads for the new key with its filter (limit 500), and favorites reload with `favorite_tables(server_name)`
- [ ] explorer actions: `Send(cmd)` → worker; `InsertSql(sql)` → `editor.set_text`; `ToggleFavorite` → `set_favorite_table` for `DbKey { server_name, database }` then favorites reload
- [ ] history actions: `Load` → editor; `Run` → editor + run; `SetFavorite`/`Delete` → store, then reload; `FilterChanged` → reload
- [ ] a `UseFailed` shows in the status line in red
- [ ] left `SidePanel` (resizable, default 260 px) explorer, right `SidePanel` (resizable, default 320 px) history, both only while connected

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.
- Never put a real hostname, user or password in code or tests: use `example.test`, `sa`, `secret`.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).
Never connect to a server on port 1433: on this machine it is a tunnel to a client's server.


## Rework round 2: fix these review findings (your code is on this branch)

### code-guidelines
# N-20 review — code-guidelines, round 1

Scope: `git diff build...HEAD` (`src/ui/app.rs` only). `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` (240 passed): all green. No `#[allow(..)]`, no dead code.

## Findings

- `src/ui/app.rs:285-289` (`show_panels`): `current_db` clones `context.database` into a new `String` every frame. This is the hot path the brief names. `Explorer::show` takes `Option<&str>`, and edition 2024 closures capture disjoint fields, so a borrow compiles: `self.session.context.as_ref().map(|c| c.database.as_str())`. The borrow ends before `apply_explorer_action` runs.
- `src/ui/app.rs:139` (`reload_history`): `self.history.filter().to_owned()` allocates for nothing. `self.history` and `self.store` are separate fields, and the returned entries are owned, so `let filter = self.history.filter();` borrows instead. This path is event-driven, not hot: minor.
- `src/ui/app.rs:156` (`reload_history_of_context`): clones the whole `DbKey` (two `String`s) to get around the `&mut self` borrow. That is acceptable off the hot path. Another option is to have `reload_history` take `&self.store` and `&mut self.history` (or return the result) so it can borrow. Minor; same pattern as `toggle_favorite:202-206`.
- `src/ui/app.rs:145-148` vs `169-171`: `reload_favorites` clears `favorites_error` when it succeeds, but `reload_history` never clears `history_error`. A read that fails once stays red in the status line after later reads succeed. The two reload helpers that sit side by side should treat errors the same way.
- `src/ui/app.rs` test name `a_new_connection_starts_the_tree_over_and_a_disconnect_emptyies_it`: typo, "emptyies" should be "empties".
- `src/ui/app.rs` test helper `click_at`: its doc says "A click on the filter box of the query log", but the function clicks at any `pos`. The doc comment describes the caller, not the helper.
- `src/ui/app.rs` test helper `text_rect`: the name says rect but it returns a `Pos2` (the centre). Its `expect("the filter box is drawn")` hard-codes one caller even though `wanted` is a parameter. Rename it (`text_center`) and make the message generic (`"{wanted} is drawn"`).





### test-coverage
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



