# Review brief M-13 — facet: architecture

You review ONE facet of card M-13. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want one window where I connect, type SQL, press Cmd/Ctrl+Enter and see the results stream in, so that the tool is usable end to end.

## Scope

- `src/ui/app.rs`: `App`
- `src/main.rs`: run `App`

## Out of scope

- anything in other modules
- persisting state
- menus

## Acceptance criteria

- [ ] not connected: a `Connect` window with the form; a submit sends `Command::Connect`; a connect error shows in the form
- [ ] connected: top bar shows the server line and a `Disconnect` button
- [ ] Cmd/Ctrl+Enter while connected and idle: `session.start_query()`, then `Command::Execute`; ignored while a query runs
- [ ] events are drained with `try_recv` every frame and passed to `session.apply`; the UI never blocks on the worker
- [ ] result sets show as selectable tabs `Result n (rows)`; the grid shows the selected set; widths are computed once per set (first frame it has rows, `sample_rows` 200) and cached
- [ ] status bar: running row count, or `n rows in x.xx s`, or the error in red
- [ ] on exit the app sends `Command::Shutdown`
- [ ] `cargo run --release` against a live server streams 1 M rows with a responsive window (checked by the overseer)


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. The card fills the file(s) `architecture.md`
assigns to it and implements the exact public signatures listed there; nothing else changes (no other
module, no `Cargo.toml`, no `lib.rs`/`mod.rs` beyond what the card names). Threading rules hold: the UI
never blocks, the DB thread owns the client, channels are `std::sync::mpsc`. Over-engineering (extra
abstractions, traits, generics nobody needs) is a finding as much as a gap.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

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


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
