# M-13 review — code-guidelines, round 1

Scope: `git diff build...HEAD` (`src/main.rs`, `src/ui/app.rs`). `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test -q`: all green.

## Findings

- `src/ui/app.rs:56-63` (`run`) with `:100` (`show_results`) — the width cache is not dropped when a query starts. `run` resets `selected_set` but not `widths`; the cache only shrinks through `widths.resize(sets.len(), ..)` in `show_results`. `run` is called after `show_results` in the frame, so if the next frame's `drain_events` already applies `ResultStarted`/`Rows` of the new query (a fast query on a local server, within one frame), `sets.len()` is 1 again, `resize` keeps the previous query's `widths[0]`, it is non-empty so it is never recomputed. Result: the old query's widths on the new set; with a different column count `show_grid`'s `debug_assert_eq!(widths.len(), columns.len())` panics in debug, and in release cells and header misalign. Violates "widths computed once per set". Fix: `self.widths.clear()` in `run` next to `self.selected_set = 0` (state that belongs to the query resets with it).
- `src/ui/app.rs:46-52` (`drain_events`) — the connect error is kept twice: `Session::apply` already stores it in `session.connect_error`, and `drain_events` clones the same message into `form.error`. `session.connect_error` is never read, so it is dead state on this path, and `form.error` is never cleared on `Connected`, so after a later `Disconnect` the form reopens with a stale error. Pick one owner: e.g. after the drain loop `self.form.error.clone_from(&self.session.connect_error)`, or a `match` arm, not an `if let` plus a clone beside `apply`.
- `src/ui/app.rs:17` — `MIN_COLUMN_WIDTH = 40.0` in `app.rs`, while `grid.rs` has its own private `MIN_COLUMN_WIDTH = 32.0` applied via `at_least`. Two constants, same name, different values, one meaning; a reader cannot tell which floor holds. Name the app one for what it is (the clamp floor of the sampled width) or reuse the grid's.
- `src/ui/app.rs:36-43` and `:185-196` — the test rebuilds `App` field by field, duplicating `new`. A `fn with_worker(worker: WorkerHandle) -> Self` used by both `new` and the test keeps the field list in one place; a new field otherwise has to be added twice.
- `src/ui/app.rs:138` — `format!("{} rows in {:.2} s", rows, elapsed.as_secs_f64())` next to `format!("{rows} rows…")`: use inline args consistently (`{rows}`); clippy `uninlined_format_args` (pedantic) flags it.

VERDICT: rework
KANBAN-DONE M-13
