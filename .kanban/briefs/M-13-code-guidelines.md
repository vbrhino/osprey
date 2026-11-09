# Review brief M-13 — facet: code-guidelines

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

Judge only this card's commits: `git diff build...HEAD`, against `## Standards` above and the brief's
Standards section. Idiomatic Rust: borrow instead of clone, no needless `String` allocation on hot paths,
`match` over chains of `if let`, no dead code, no `#[allow(..)]` to silence clippy.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# M-13 review — code-guidelines, round 1

Scope: `git diff build...HEAD` (`src/main.rs`, `src/ui/app.rs`). `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test -q`: all green.

## Findings

- `src/ui/app.rs:56-63` (`run`) with `:100` (`show_results`) — the width cache is not dropped when a query starts. `run` resets `selected_set` but not `widths`; the cache only shrinks through `widths.resize(sets.len(), ..)` in `show_results`. `run` is called after `show_results` in the frame, so if the next frame's `drain_events` already applies `ResultStarted`/`Rows` of the new query (a fast query on a local server, within one frame), `sets.len()` is 1 again, `resize` keeps the previous query's `widths[0]`, it is non-empty so it is never recomputed. Result: the old query's widths on the new set; with a different column count `show_grid`'s `debug_assert_eq!(widths.len(), columns.len())` panics in debug, and in release cells and header misalign. Violates "widths computed once per set". Fix: `self.widths.clear()` in `run` next to `self.selected_set = 0` (state that belongs to the query resets with it).
- `src/ui/app.rs:46-52` (`drain_events`) — the connect error is kept twice: `Session::apply` already stores it in `session.connect_error`, and `drain_events` clones the same message into `form.error`. `session.connect_error` is never read, so it is dead state on this path, and `form.error` is never cleared on `Connected`, so after a later `Disconnect` the form reopens with a stale error. Pick one owner: e.g. after the drain loop `self.form.error.clone_from(&self.session.connect_error)`, or a `match` arm, not an `if let` plus a clone beside `apply`.
- `src/ui/app.rs:17` — `MIN_COLUMN_WIDTH = 40.0` in `app.rs`, while `grid.rs` has its own private `MIN_COLUMN_WIDTH = 32.0` applied via `at_least`. Two constants, same name, different values, one meaning; a reader cannot tell which floor holds. Name the app one for what it is (the clamp floor of the sampled width) or reuse the grid's.
- `src/ui/app.rs:36-43` and `:185-196` — the test rebuilds `App` field by field, duplicating `new`. A `fn with_worker(worker: WorkerHandle) -> Self` used by both `new` and the test keeps the field list in one place; a new field otherwise has to be added twice.
- `src/ui/app.rs:138` — `format!("{} rows in {:.2} s", rows, elapsed.as_secs_f64())` next to `format!("{rows} rows…")`: use inline args consistently (`{rows}`); clippy `uninlined_format_args` (pedantic) flags it.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
