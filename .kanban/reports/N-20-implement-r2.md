# N-20 implement — r2

Branch `N-20`, commit `24c443b` — `N-20: borrow instead of clone per frame, show the run in its
log, clear a retired failure, cover the panel paths`. Only `src/ui/app.rs` touched (377 +, 52 -).

## r1 findings fixed

**code-guidelines (rework)**

| finding | fix |
|---|---|
| `show_panels` cloned `context.database` every frame | `map(\|context\| context.database.as_str())`; edition-2024 closures capture `self.explorer`/`self.favorites` disjointly, so the borrow of `self.session` compiles and ends before `apply_explorer_action` |
| `reload_history` allocated the filter | `read_history` borrows: `store.history(key, self.history.filter(), HISTORY_LIMIT)` |
| `reload_history_of_context` cloned the `DbKey` | `read_history` returns owned entries, so the context is borrowed in place — no clone |
| `history_error` never cleared while `favorites_error` was | `set_history` clears `history_error` on `Some(Ok(_))`, symmetric with `reload_favorites` |
| test name `…disconnect_emptyies_it` | `…disconnect_empties_it` |
| `click_at` doc described its caller | "A press of the primary button at `pos`." |
| `text_rect` returned a `Pos2`, `expect` hard-coded one caller | renamed `text_center`, `unwrap_or_else(\|\| panic!("{wanted} is drawn"))` |

`toggle_favorite` still clones `server_name` — it is needed to build the owned `DbKey`; the review
called that pattern acceptable.

**architecture**

- `history_error` cleared on a successful read (as above).
- `record` now reloads the log after the store took the query, so a run (and a history `Run`, with
  its new `run_count`/`last_run`) appears in the panel at once. `architecture.md` lists *run* among
  the discrete actions that may touch the store; still no store call per frame.

## New shape of the history paths

`read_history(&self, key) -> Option<Result<Vec<HistoryEntry>, StoreError>>` (house style, like
`reload_profiles`) and `set_history(&mut self, loaded)`; `reload_history_of_context` combines them.
No allocation on the frame path, one place where the read failure and its retirement live.

## Tests

Renamed/trimmed: `an_explored_answer_fills_the_tree_and_is_not_asked_again` (the two asserts that
restated `Session::apply` are gone, per the review).

Added (each with the bug it catches above it):
`a_second_connection_starts_the_tree_over_without_a_disconnect`,
`a_late_answer_after_a_disconnect_is_not_taken_into_the_tree`,
`a_tree_command_goes_to_the_worker`, `a_tree_select_lands_in_the_editor`,
`a_run_shows_up_in_the_log_it_just_wrote`, `the_log_lists_the_last_five_hundred_queries`,
`a_star_without_a_context_writes_nothing`,
`a_failed_database_switch_is_retired_by_a_reconnect_and_a_disconnect`,
`a_panel_that_cannot_write_the_store_says_so_in_the_status_line` (star, history-star, delete — each
asserted after its own action, since one status field holds the last failure),
`a_panel_that_cannot_read_the_store_says_so_until_the_store_answers_again` (both read failures and
their clearing; tables renamed away and back, so no DDL is duplicated in the test).

Helper added: `panels_in_window(app, high)` — egui leaves what does not fit the screen out of the
shapes, so the 500-row list is counted in a tall window.

## Mutation check (same method as the test-coverage review)

Mutants applied to a scratch copy, full lib suite on each: `Send(_) => {}`, `InsertSql(_) => {}`,
no `explorer.reset()` on Connected, `HISTORY_LIMIT = 5`, `HISTORY_LIMIT = 501`, no `use_error` clear
on Connected, no clear on Disconnected, dropped messages `history is not shown` / `favorites are not
shown` / `the query is not starred`, no clearing of `history_error` / `favorites_error` on success,
`toggle_favorite` guard replaced by `unwrap_or_default()`, no reload after `record`, no favorites
reload after a star — **all killed**.

One mutant survives and is equivalent, not a gap: dropping only the `continue` while keeping
`self.explorer.apply(&event)`. Nothing in the app or in `Session::apply` acts on
`Explored`/`ExploreFailed`, so no test can tell the two apart. What is pinned instead is the
consumption itself: the answered node is drawn and never re-asked, and an answer with a stale
request id is not taken into the tree.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy `Finished`, no warnings; `cargo test -q` → lib 247 passed / 0 failed / 3 ignored,
examples 2 passed, `tests/live.rs` 22 ignored. Lib suite run 3× in a row, identical.

## Left open

- The reset on `Disconnected` cannot be pinned on its own: both side panels are gated on an open
  connection, so anything it forgets is cleared again by the reset on `Connected` before it could be
  drawn. It is kept because AC2 asks for it, and the Connected-side reset is pinned by
  `a_second_connection_starts_the_tree_over_without_a_disconnect`.
- `history_error` holds one message, so a burst of failures shows the last one; the status line has
  one field per panel by design.
- Nothing outside `src/ui/app.rs` changed; no public signature added or changed.

KANBAN-DONE N-20
