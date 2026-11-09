# M-13 — implement report (r2, review rework)

Branch `kanban/M-13`, commit `799b600 M-13: address review: widths per query, one owner for the connect error, drained and sampled widths tested`.
Files touched: `src/ui/app.rs` only (`src/main.rs` unchanged since r1; scope still `app.rs` + `main.rs`).

## Findings and what closed them

| # | Review | Finding | Fix in `src/ui/app.rs` |
|---|---|---|---|
| 1 | arch | empty `widths` handed to `show_grid` for a set with columns but no rows → `debug_assert_eq!` panic in debug, misaligned cells in release | `show_results` now draws a set without cached widths with a flat `vec![MIN_SAMPLED_WIDTH; set.columns().len()]` (never cached); only sampled widths go into the cache, so the grid always gets one width per column |
| 2 | arch, cg, tc | width cache keyed by set index outlives the query: `run()` reset `selected_set` but not `widths`, so a fast new query kept the old `widths[0]` and never resampled | `run()` now does `self.widths.clear()` next to `self.selected_set = 0`; the cache step moved out of `show_results` into `ensure_widths(index, char_width)` (no `Ui` needed) |
| 3 | arch, cg | connect error held twice: `if let` + clone beside `apply`, `session.connect_error` never read, `form.error` never cleared on `Connected` | one `match` in `drain_events`: `ConnectFailed` → `form.error = Some(msg)`, `Connected \| Disconnected` → `form.error = None`. `Session::connect_error` stays the reducer's own record (set by `apply`, read by its tests) and is deliberately **not** read by the UI — the form is the only place a connect error is shown, and it also holds validation errors that `Session` never sees |
| 4 | cg | `MIN_COLUMN_WIDTH = 40.0` in app.rs vs `grid.rs`'s private `MIN_COLUMN_WIDTH = 32.0` | app constants renamed `MIN_SAMPLED_WIDTH` / `MAX_SAMPLED_WIDTH` (40/400, the clamp floor/ceiling of a sampled width); grid's `at_least(32.0)` untouched |
| 5 | cg | test rebuilt `App` field by field, duplicating `new` | `App::with_worker(worker: WorkerHandle) -> Self`; `new` spawns and calls it, the test helper passes its own channels to it |
| 6 | cg | `format!("{} rows in {:.2} s", …)` next to `format!("{rows} rows…")` | `let secs = elapsed.as_secs_f64(); format!("{rows} rows in {secs:.2} s")` — inline args throughout |
| 7 | tc | width cache untested (hid finding 2) | `ensure_widths` extracted; tests `a_new_query_drops_the_widths_of_the_one_it_replaces` (3-col query → 5-col query in one drain) and `a_set_is_sampled_once_and_only_once_it_has_rows` (no rows → nothing sampled; more rows → widths unchanged) |
| 8 | tc | test helper dropped the events sender, so `drain_events` had no coverage | helper returns `(App, Receiver<Command>, Sender<Event>)`; tests `a_connect_failure_shows_in_the_form_and_a_connect_clears_it` and `one_drain_hands_over_every_queued_event` (`ResultStarted` + `Rows` + `QueryDone` in one drain → grid rows and `Status::Done`) |
| 9 | tc | closed-channel branch of `send` untested | `a_command_to_a_stopped_db_thread_fails_the_query` — receiver dropped, `run` must leave `Status::Failed`, not `Running` |
| 10 | tc | accepted run never checked `is_running()` or the `selected_set = 0` reset | `a_query_starts_only_when_connected_and_idle` starts from `selected_set = 2` and asserts `selected_set == 0` and `session.is_running()` after the accepted run |
| 11 | tc | status text built inline, format unchecked | `status_text(&Status) -> Option<String>` extracted (colour stays in `show_status`); `the_status_line_counts_rows_and_shows_two_decimal_seconds` asserts `"10 rows in 1.50 s"`, `"7 rows…"`, the failure message, and `Idle → None` |

`on_exit_ends_the_db_thread` kept as the reviewer accepted it.

## Tests now in `src/ui/app.rs`

8 (was 2). Each was mutation-checked — the table below is the observed result of breaking the code on purpose and running `cargo test --lib ui::app`:

| Mutation | Test that fails |
|---|---|
| drop `self.widths.clear()` from `run` | `a_new_query_drops_the_widths_of_the_one_it_replaces` |
| drop `self.selected_set = 0` from `run` | `a_query_starts_only_when_connected_and_idle` |
| drop the `ConnectFailed` arm from `drain_events` | `a_connect_failure_shows_in_the_form_and_a_connect_clears_it` |
| `while let Ok(…)` → `if let Ok(…)` in `drain_events` | `one_drain_hands_over_every_queued_event` (+ the widths-across-queries test) |
| `{secs:.2}` → `{secs:.1}` | `the_status_line_counts_rows_and_shows_two_decimal_seconds` |
| drop the `!widths[index].is_empty()` guard in `ensure_widths` | `a_set_is_sampled_once_and_only_once_it_has_rows` |
| `send` ignores a closed channel | `a_command_to_a_stopped_db_thread_fails_the_query` |

All mutations were reverted; the tree is clean.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green, exit 0 — clippy `Finished dev profile` with no warnings (no `#[allow(..)]`, no `unwrap`/`expect` outside tests); `cargo test -q`: 88 passed / 0 failed / 2 ignored (lib), 6 ignored (`tests/live.rs`, needs a server), 2 passed (example). `cargo build --release` compiles; a 5 s run of `target/release/mssql-ui` opened the window with no output and no panic.

## Left open

- Last acceptance criterion — `cargo run --release` against a live server streaming 1 M rows with a responsive window — is the overseer's check. No SQL Server was reachable from this worktree (`tests/live.rs` stays ignored; a port probe was blocked by the local arbiter).
- `Session::connect_error` is not read by the UI (see finding 3): the form owns what it displays. If the next round prefers the other side of arch finding 3, the change is one line in `drain_events` plus dropping `form.error` handling — it costs the validation errors, which is why it was not taken.
- Query cancel/timeout stays deferred per `architecture.md`.

KANBAN-DONE M-13
