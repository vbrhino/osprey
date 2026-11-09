# Review brief M-13 — facet: test-coverage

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

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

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

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
