# P-24 implement — round 2

Branch `kanban/P-24`, commit `0e6a8dc` (on top of `58dd24e`). Worktree
`/Users/rhino/Work/.worktrees/mssql-ui/P-24`. Nothing pushed.

## What changed

### architecture, r1

- **Tab identity of the results area** (`src/ui/app.rs`, `src/ui/app/view.rs`).
  `tab_address` (a bare `usize`) is replaced by `ShownTab { address, title }` and `shown_tab()`:
  the app recognises the tab on screen by where it sits in `Tabs`' list *and* what it is called.
  `Tabs::close` moves the tab beside the closed one into its slot at the same address, so the
  address alone read the closed tab's selected result tab, widths, open cell and script onto the
  survivor. `results_of`, `show_tab_results` and `show_plans` compare `ShownTab`.
  - Why not an id on `Tab`: both reviews suggested a counter in `Tabs`. That needs a public field
    or accessor on `Tab`/`Tabs`, which `.kanban/architecture.md` fixes and `src/ui/tabs.rs` is out
    of this card's scope, so the fix stays inside the app and the grid.
- **Widths are validated against the set on hand** (`src/ui/app/view.rs`). `ensure_widths` samples
  again when the cached widths count another number of columns than the set in that slot, and
  `show_slot` hands `show_grid` the flat widths instead of a sample whose column count differs.
  That removes the `debug_assert_eq!(widths.len(), rs.columns().len())` panic and the wrong-column
  cells even if a tab is recognised by its slot alone.
- **No chunk copy for the count** (`src/ui/app.rs`). The `Event::Rows` arm no longer clones the
  chunk (arena + offsets, up to 2 000 rows) to hand the reducer something to read a number out of.
  `add_rows` returns the rows the tab took and the arm adds that to `session.status`'s running
  count. `Session::apply`'s `Rows` arm is unchanged and still covered by the session's own tests.
- **Two writers of `session.status`** (finding 3): unchanged, as the AC needs the failure there.
  Noted below for P-31.

### code-guidelines, r1

- 1 (chunk copy): fixed, as above.
- 2 (`tab_address` as identity): fixed by `ShownTab`.
- 3 (`&mut Tab` on read-only paths): `set_of`, `slot_index` and `slot_count` now take `&Tab`.
  `Tabs::active_ref` was not added — a new public item on another card's fixed interface. The
  read-only callers (`show_status`, `query_status`, `show_result_menus`, `copy_set`) still take
  `&mut self` because `Tabs::running` does. The `Plan` arm of `slot_index` is documented: plans
  have no slot and nothing asks for one while they are on screen.
- 4 (`streaming`): now `self.tabs.running(query_id).filter(|tab| …)`.
- 5 (duplicated guard): `run` and `explain` call one `refused_while_running()`.
- 6 (`result_slots` allocating labels per frame): left as is, as the review itself allowed.

### test-coverage, r1 — 18 tests added (568 → 586)

`src/ui/app/tests/tabs.rs`:

1. `end_running_tab`: `disconnecting_ends_the_query_in_the_tab_that_ran_it` (rows streaming, then
   `Disconnected` → tab `Failed("disconnected")`, `tabs.running` cleared, line says
   `disconnected`) and `a_stopped_database_thread_ends_the_query_in_flight` (command receiver
   dropped → `the database thread stopped`, running cleared).
2. `a_set_announced_past_the_ones_before_it_arrives_with_empty_places` and
   `a_chunk_that_arrived_without_a_result_started_brings_its_own_columns` — the two session tests
   ported to the app, where the logic now lives; both send `set_index` and columns through
   `drain_events`.
3. `rows_land_in_the_tab_that_ran_them_and_the_status_line_follows_them` strengthened: the
   session's count is set to a number the tab never reached, so a status line reading
   `session.status` fails. `the_status_line_falls_back_to_the_session_while_no_tab_runs_the_query`
   pins the other side.
4. The capacity path still has no cheap seam (see Open), so the routing of a tab-level end is
   covered instead: `a_query_that_finishes_ends_in_the_tab_that_ran_it_whichever_tab_is_on_screen`
   and `a_query_that_fails_fails_the_tab_that_ran_it_whichever_tab_is_on_screen` (finding 10 as
   well) — the running tab's own `status` is asserted, the tab on screen stays `Idle`, and
   `tabs.running` is cleared.
5. `switching_tabs_retires_the_widths_the_cell_and_the_script_of_the_other_tab` and
   `closing_the_tab_on_screen_gives_the_tab_that_takes_its_place_its_own_results` — the reviewer's
   repro: tab 1 with two 3-column sets, its second set selected and sampled; tab 2 with one
   2-column set; close tab 1 and assert the survivor starts at its own first set, is sampled for
   its own two columns, and its rows are drawn at all.
6. `copying_from_a_pinned_result_tab_copies_the_pinned_set` and
   `the_viewer_of_a_pinned_result_tab_shows_a_cell_of_the_pinned_set` (`src/ui/app/tests/export.rs`)
   — pin set 0, replace set 0, then copy and view through `Pinned(0)`.
7. `pinning_keeps_the_set_on_screen_and_not_the_first_of_the_tab` — two sets, `Result 2` selected,
   the pinned copy's title and rows asserted.
8. `a_plan_request_while_another_tab_runs_is_refused_and_said`,
   `a_refusal_is_forgotten_by_the_next_request_that_goes_through` and
   `a_refusal_is_forgotten_by_a_run_that_goes_through_the_gate`.
9. `tabs_the_store_cannot_be_read_from_are_said_and_leave_a_buffer`,
   `tabs_the_store_will_not_take_are_said_and_stay_unsaved` (the store was not told, so
   `saved_tabs` is unchanged and the next call asks again) and
   `an_app_without_a_store_starts_with_one_empty_tab_and_saves_nothing`; the comment on
   `the_app_starts_with_the_tabs_the_store_saved` no longer promises what that test does not check.

Each new test was checked against the bug it names: reverting the identity to the address alone,
reading `session.status` in `query_status`, dropping `end_running_tab` from `Disconnected` or from
`send`, writing the query's status to the active tab, removing the gap fill in `set_at`, removing
the "chunk brings its own columns" branch, pinning `0` instead of the set on screen, counting a
pinned slot from the tab's own sets, dropping the `explain` refusal, swallowing the store's tabs
errors, and marking failed tabs as saved — every one of those now fails a test.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Clean. lib: `586 passed; 0 failed; 4 ignored`. live: `43 ignored`. integration: `2 passed`.

## Left open

- **`result too large` is still only covered by the `#[ignore]`d 4 GiB test.** `CapacityError`
  needs 4 GiB of cell text: `ResultSet::append` decides on `text.len()`, so there is no cheap way
  to reach it without a test-only capacity in production code, which this card's constraints rule
  out. The failure's routing (a tab's own status is terminal, later chunks and `QueryDone` do not
  reopen it) is now covered through `QueryFailed` and the disconnect tests.
- **A tab that takes another's place keeps its results area only while it is also called the
  same.** `ShownTab` is address plus title: closing a tab and having a differently titled tab move
  into its slot is caught; an identically titled survivor in the same slot keeps the closed tab's
  widths (re-sampled by the column-count guard), open cell and script until it is renamed. A
  stable id on `Tab` would close this; it is not this card's interface to change.
- **`query_sql` is retired with the tab it was read from**, so an `INSERT` export from a tab
  switched back to names `[dbo].[export]` instead of the table of its own last query until that tab
  runs again.
- **The editor's cursor is one egui id for every tab** (`EDITOR_ID` in `src/ui/app.rs`): a
  quick-search insertion after a tab switch can land at the position the previous tab's buffer had.
  Fixing it means a per-tab editor id in `src/ui/editor.rs`, outside this card's scope.
- **For P-31:** `session.status` has two writers — `Session::apply` and the app's row counting plus
  the `result too large` failure in `add_rows`. Any change to the reducer's terminal-state rule has
  to keep them in step.

KANBAN-DONE P-24
