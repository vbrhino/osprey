# M-13 — App: wire worker, form, editor, session and grid into the window

You implement card M-13 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/M-13-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Implement `App` in `src/ui/app.rs` and make `src/main.rs` run it. Acceptance criteria in the card. Drawing code
needs no tests; there is no pure logic left here (it lives in `Session`).

## Constraints
- `App` private fields: `worker: WorkerHandle`, `session: Session`, `form: ConnectForm`, `editor: Editor`,
  `selected_set: usize`, `widths: Vec<Vec<f32>>`.
- `App::new(cc)`: `let ctx = cc.egui_ctx.clone(); spawn(move || ctx.request_repaint())`.
- Layout per frame: `TopBottomPanel::top` (connection), `TopBottomPanel::bottom` (status),
  `TopBottomPanel::top("editor").resizable(true)` (editor), `CentralPanel` (set tabs + `show_grid`).
  Use the panel API that `eframe::App` in 0.37 hands you (read `epi.rs`; the method may receive `&mut Ui` or `&Context`).
- Char width for `column_widths`: width of `'0'` in the body font via `ui.fonts(|f| f.glyph_width(&font_id, '0'))`
  or the 0.37 equivalent; min 40, max 400.
- Shutdown: implement `on_exit` (or `Drop` if 0.37 has no `on_exit`).
- `main.rs`: `NativeOptions` with `viewport: egui::ViewportBuilder::default().with_inner_size([1200.0, 800.0])`.

## Pointers
- `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/eframe-0.37.0/src/epi.rs` — `App` trait. `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/egui-0.37.0/src/containers/panel.rs`.
- All of `src/` except `app.rs` is done; read the public APIs you call.

## Boundaries
Only `src/ui/app.rs` and `src/main.rs`.

## Acceptance criteria
- [ ] not connected: a `Connect` window with the form; a submit sends `Command::Connect`; a connect error shows in the form
- [ ] connected: top bar shows the server line and a `Disconnect` button
- [ ] Cmd/Ctrl+Enter while connected and idle: `session.start_query()`, then `Command::Execute`; ignored while a query runs
- [ ] events are drained with `try_recv` every frame and passed to `session.apply`; the UI never blocks on the worker
- [ ] result sets show as selectable tabs `Result n (rows)`; the grid shows the selected set; widths are computed once per set (first frame it has rows, `sample_rows` 200) and cached
- [ ] status bar: running row count, or `n rows in x.xx s`, or the error in red
- [ ] on exit the app sends `Command::Shutdown`
- [ ] `cargo run --release` against a live server streams 1 M rows with a responsive window (checked by the overseer)

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).


## Rework round 2: fix these review findings (your code is on this branch)

### architecture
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





### code-guidelines
# M-13 review — code-guidelines, round 1

Scope: `git diff build...HEAD` (`src/main.rs`, `src/ui/app.rs`). `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test -q`: all green.

## Findings

- `src/ui/app.rs:56-63` (`run`) with `:100` (`show_results`) — the width cache is not dropped when a query starts. `run` resets `selected_set` but not `widths`; the cache only shrinks through `widths.resize(sets.len(), ..)` in `show_results`. `run` is called after `show_results` in the frame, so if the next frame's `drain_events` already applies `ResultStarted`/`Rows` of the new query (a fast query on a local server, within one frame), `sets.len()` is 1 again, `resize` keeps the previous query's `widths[0]`, it is non-empty so it is never recomputed. Result: the old query's widths on the new set; with a different column count `show_grid`'s `debug_assert_eq!(widths.len(), columns.len())` panics in debug, and in release cells and header misalign. Violates "widths computed once per set". Fix: `self.widths.clear()` in `run` next to `self.selected_set = 0` (state that belongs to the query resets with it).
- `src/ui/app.rs:46-52` (`drain_events`) — the connect error is kept twice: `Session::apply` already stores it in `session.connect_error`, and `drain_events` clones the same message into `form.error`. `session.connect_error` is never read, so it is dead state on this path, and `form.error` is never cleared on `Connected`, so after a later `Disconnect` the form reopens with a stale error. Pick one owner: e.g. after the drain loop `self.form.error.clone_from(&self.session.connect_error)`, or a `match` arm, not an `if let` plus a clone beside `apply`.
- `src/ui/app.rs:17` — `MIN_COLUMN_WIDTH = 40.0` in `app.rs`, while `grid.rs` has its own private `MIN_COLUMN_WIDTH = 32.0` applied via `at_least`. Two constants, same name, different values, one meaning; a reader cannot tell which floor holds. Name the app one for what it is (the clamp floor of the sampled width) or reuse the grid's.
- `src/ui/app.rs:36-43` and `:185-196` — the test rebuilds `App` field by field, duplicating `new`. A `fn with_worker(worker: WorkerHandle) -> Self` used by both `new` and the test keeps the field list in one place; a new field otherwise has to be added twice.
- `src/ui/app.rs:138` — `format!("{} rows in {:.2} s", rows, elapsed.as_secs_f64())` next to `format!("{rows} rows…")`: use inline args consistently (`{rows}`); clippy `uninlined_format_args` (pedantic) flags it.




### test-coverage
# M-13 review — test-coverage, round 1

Scope: `git diff build...HEAD` (`src/ui/app.rs`, `src/main.rs`). `cargo test -q --lib ui::app`: 2 passed.

## Findings

1. `src/ui/app.rs:103,122` — width cache is never tested, and the missing test hides a real bug. `widths` is only truncated by `resize(sets.len())` in a frame where it is drawn; `run()` (`:56-63`) resets `selected_set` but not `widths`. A fast query whose `ResultStarted` + `Rows` arrive before the next frame draws again finds `widths[0]` still holding the previous query's widths. `is_empty()` is false, so nothing is recomputed: `show_grid` hits its `debug_assert_eq!(widths.len(), columns.len())` panic in debug builds when the column count changed, and shows wrong widths in release builds. AC "widths are computed once per set … and cached" needs a test that would fail here: run query 1 (3 columns, rows), then run query 2 with 5 columns and rows in one drain, and check the widths fit the new set. Move the cache step out of `show_results` into a pure helper (e.g. `ensure_widths(&mut self, index, char_width)`) so the test needs no `Ui`. Also test that a second frame with more rows keeps the widths it already computed, and that a set with 0 rows gets no widths.
2. `src/ui/app.rs:186-201` — `app_on_test_channels` drops the events sender (`_events`) when it returns, so no test can feed events. `drain_events` (`:46-53`) has no coverage. Untested parts:
   - AC "a connect error shows in the form": `Event::ConnectFailed` → `form.error`. Removing lines 48-50 fails no test.
   - AC "events are drained with `try_recv` … passed to `session.apply`": no test drains several queued events in one call (e.g. `Connected` + `ResultStarted` + `Rows` → `session.server` set, row count updated). A version that drains one event per frame, or none, still passes.
   Return the sender from the helper and add these tests.
3. `src/ui/app.rs:66-70` — `send`'s closed-channel branch (`Status::Failed("the database thread stopped")`) is untested. If it regressed to silently dropping the command, a dead worker would leave the UI stuck in `Running` forever, because `run` already called `start_query`. Test: drop the receiver, call `run`, assert `Status::Failed`.
4. `src/ui/app.rs:207-229` — `a_query_starts_only_when_connected_and_idle` never checks `session.is_running()` after the accepted run, and never checks the reset `selected_set = 0` (`:61`). Without that reset, a new query with fewer sets than the old tab index indexes `widths[index]` / `sets[index]` out of bounds in `show_results` (`:121-134`) and panics. Assert `selected_set == 0` after a run that started from `selected_set = 2`.
5. `src/ui/app.rs:138-153` — AC status bar: the `"{n} rows in {:.2} s"` / `"{rows} rows…"` text is built inline in drawing code, so nothing checks the two-decimal format the AC requires. Pull out a pure `status_text(&Status) -> Option<String>` (the colour stays in `show_status`) and test the `Done` format, e.g. 1.5 s → `"10 rows in 1.50 s"`. Low severity.

`on_exit_ends_the_db_thread` is fine: it would fail if `on_exit` stopped sending `Shutdown`.

The window-drawing ACs (top bar, Connect window, tabs, Disconnect button) are drawing code and are exempt. The 1 M-row live run is checked by the overseer.



