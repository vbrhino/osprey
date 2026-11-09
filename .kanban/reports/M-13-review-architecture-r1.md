# M-13 review — architecture (r1)

Scope check: diff `build...HEAD` touches only `src/ui/app.rs` and `src/main.rs`. Public surface matches
architecture.md (`App` private fields, `App::new(&CreationContext)`, `impl eframe::App`). Threading holds:
`try_recv` drain, `std::sync::mpsc` via `WorkerHandle`, worker owns the client, repaint via `notify`.
No extra traits/generics. `fmt`, `clippy -D warnings`, `test` green.

## Findings

1. `src/ui/app.rs:122-134` — the width cache hands `show_grid` an empty `widths` for any set that has
   columns but no rows: every query between `ResultStarted` and its first `Rows` chunk, and permanently
   for a 0-row result (`SELECT * FROM t WHERE 1=0`). `show_grid` then hits its
   `debug_assert_eq!(widths.len(), rs.columns().len())` (grid.rs:40), and the header's `col` calls exceed
   the pre-allocated columns, which `egui_extras` turns into `panic!` under debug assertions
   (`log_or_panic!`, table.rs:1287) and an error log every frame in release. Why it matters: `cargo run`
   (debug) crashes on the first query; the "computed once, cached" contract between App and grid
   (one width per column) is broken. Fix: until a set has rows, pass `vec![MIN_COLUMN_WIDTH; columns]`
   (not cached) or skip the grid; cache only the sampled widths.

2. `src/ui/app.rs:56-62` with `:103` — `run()` resets `selected_set` but not `widths`. `ui()` drains
   events before `show_results`, so when the new query's `ResultStarted`/`Rows` arrive in the frame
   after `run()` (the worker requests that repaint), `widths.resize(len)` keeps the previous query's
   entry for index 0; it is non-empty, so it is never recomputed. New set 0 is drawn with the old
   query's widths — wrong count when the column count differs (same assert/panic as #1), wrong sizes
   otherwise. Why it matters: the cache is keyed by set index but outlives the query it was computed
   for; "widths computed once per set" is violated. Fix: `self.widths.clear()` in `run()` next to
   `selected_set = 0`.

3. `src/ui/app.rs:46-50` — `drain_events` copies `ConnectFailed` into `form.error` while
   `Session::connect_error`, the field architecture.md designates for it, is set by `apply` and never
   read. Two holders of the same state. Minor: either show `session.connect_error` in the form, or
   accept the copy and note that `Session::connect_error` is unused by the UI.

VERDICT: rework

KANBAN-DONE M-13
