# P-24 — App: tabs own the results; restore tabs on start

You implement card P-24 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/P-24-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Wire `Tabs` into `src/ui/app.rs` and move result rows out of `Session` as in `.kanban/architecture.md`.

## Constraints
- Update `src/ui/session.rs` tests that relied on `sets` to assert the row count instead.

## Boundaries
`src/ui/app.rs`, `src/ui/session.rs` (as in Scope).

## Acceptance criteria
- [ ] `Rows`/`ResultStarted` go to `tabs.running(query_id)`; a tab that is gone drops them; an `append` `CapacityError` fails the query in that tab (`result too large`)
- [ ] the session keeps `query_id`, `status`, `server`, `context`; the status line shows the running tab's status
- [ ] each tab shows its own result tabs, plan tab and pinned sets (pinned as extra result tabs with a 📌 and a close button)
- [ ] a `Definition` answer opens in a new tab titled after the object
- [ ] tabs are saved (`save_tabs`) on exit and every 30 s when changed; restored on start
- [ ] a run is refused while another tab runs (status: `another query is running`)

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

### architecture
# P-24 review — architecture, round 1

Scope `git diff build...HEAD`: only `src/ui/app.rs` (+ its existing `app/` submodules and tests) and `src/ui/session.rs`. No `Cargo.toml`, `lib.rs`, `mod.rs` or other module touched. `Session` matches the fixed interface (no `sets`; `server`, `context`, `query_id`, `status`, `connect_error`). Channels stay `std::sync::mpsc`; the DB thread keeps the client. `cargo fmt --check`, `clippy -D warnings`, `cargo test` are green (568 passed).

## Findings

- `src/ui/app.rs:732` (`tab_address`) + `src/ui/app/view.rs:52` (`show_tab_results`) — the app tells tabs apart by the memory address of the `Tab` inside `Tabs`' `Vec`. `Tabs::close` does `Vec::remove`, which shifts the next tab into the closed tab's slot **at the same address**, and closing the only tab overwrites `tabs[0]` in place. Either way `results_of` still matches, so `widths`, `cell`, `query_sql` and `tab` of the closed tab stay in use for a different tab. Repro: two tabs, each with a result (A: 3 columns, B: 2 columns). Make A active, look at its grid so its widths get sampled, then close A. B moves to index 0 and `show_slot` (`view.rs:331`) passes A's 3 widths to B's 2-column set. That trips `show_grid`'s `debug_assert_eq!(widths.len(), rs.columns().len())`, so a debug build panics, and a release build puts cells in the wrong columns. The stale `query_sql` also names the wrong table in an `INSERT` export. The opposite case is harmless but shows the same flaw: `Vec` growth on `add` moves every tab and resets the view state. Why it matters: the per-tab view state hangs on an identity that `Tabs` does not provide, and nothing in the fixed API guarantees it. Possible fix: reset whenever the bar changes the strip (`show_bar` runs inside `show_editor`, so compare `tabs.saved().len()` or the active title/buffer before and after), or at least resample when `widths[index].len() != set.columns().len()` and drop a cell or `query_sql` that does not belong to the set on screen. Either fix needs a test that closes the active tab next to a tab with a different column count.
- `src/ui/app.rs:295` — every `Rows` chunk is deep-cloned (arena + offsets, up to 2 000 rows) on the UI thread just so `Session::apply` can read `row_count()`. That doubles the UI-side copy cost of every result, against the performance rules ("no per-row allocation on the hot path"; the arena is filled once). Count first and move second instead: `let n = rows.row_count();` then add `n` to `session.status` (the field is `pub`), or pass `Session::apply` a `Rows` event carrying only the count. Non-blocking alone, but it is an avoidable copy of every result byte.
- `src/ui/app.rs:409` — `add_rows` writes `self.session.status = Failed("result too large")` itself, after `session.apply(Rows)` has already counted that chunk. The session's status now has two writers, the reducer and the app. Acceptable, because the AC needs the failure in the session's status and `accepts()` then keeps it terminal. Note it for P-31: any later change to the reducer's terminal-state rule has to keep this second writer in step.




### code-guidelines
# P-24 review — code-guidelines (r1)

`cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` clean; no `#[allow]` added.

## Findings

1. src/ui/app.rs:235 — `rows.clone()` of every `Event::Rows` chunk, only so `Session::apply` can read `row_count()` — full arena copy of every chunk on the hottest path; the comment's "worth the copy" is not true: the count is all the session needs. Give `Session` a count-only entry (e.g. `fn add_rows(&mut self, query_id, n: u64)` using `accepts`) or read `row_count()` before `add_rows` moves the chunk, and call that. (Real defect: needless allocation on a hot path.)
2. src/ui/app.rs:505 — `tab_address` uses `std::ptr::from_ref(tab).addr()` as tab identity — a `Vec<Tab>` address moves on `remove`/push and can be reused by a different tab after close+add: closing a tab before the active one resets `tab`/`widths`/`cell`/`query_sql` (and drops the plan error) of the surviving tab; a new tab can inherit stale widths/cell. Give `Tab` an id (counter in `Tabs`) and compare that.
3. src/ui/app.rs:510-540 — `set_at`, `set_of`, `slot_index`, `slot_count` take `&mut Tab` though only `set_at` mutates; this forces `&mut self` on read-only paths (`show_status`, `query_status`, `show_result_menus`, `copy_set`). Add `Tabs::active_ref(&self)` / `running_ref` and take `&Tab`. `slot_index` returning `0` for `Plan` is an arbitrary arm; callers never use it for `Plan`.
4. src/ui/app.rs:288 — `streaming`: `if matches!(..) { Some(tab) } else { None }` → `.filter(|tab| matches!(tab.status, Status::Running { .. }))`.
5. src/ui/app/run.rs:742,764 — identical 4-line "another query is running" guard in `run` and `explain` (also `run_error = None`); extract one `fn refused_while_running(&mut self) -> bool`.
6. src/ui/app/view.rs:911 — `result_slots` builds a `Vec<(ResultsTab, String)>` with `format!` every frame, even when nothing changed; acceptable for UI, but `Plan` label `to_owned()` could be a `Cow`/`&'static str`. Low priority.

## Verdict





### test-coverage
# P-24 review — test-coverage, round 1

Scope: `git diff build...HEAD` (58dd24e). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q`: green (568 passed, 4 ignored in the lib target).

## Findings

1. `src/ui/app.rs:431` (`end_running_tab`, called from `Disconnected` and from `send` on a closed channel) — no test. The disconnect tests in panels/gate/connection/catalog never have a query running, and nothing tests "database thread stopped" while a tab runs. If the call is dropped, `tabs.running` keeps the dead query. `query_status` (`view.rs:337`) then shows the tab's frozen `N rows…` and hides `disconnected`/`the database thread stopped`, and that tab still accepts events. Add: run, then `Disconnected` (and a closed command channel), then assert the status line shows `disconnected` and `tabs.running(id)` is `None`.

2. `src/ui/app.rs:402` and `:737` (`set_at` gap fill, plus a chunk with no `ResultStarted` taking the set whole) — coverage lost. The session tests `result_started_creates_the_set_at_its_index` and `rows_at_a_fresh_set_index_bring_their_own_columns` were deleted with the logic and not ported to the app, where the logic now lives. Breaking it is a panic (index into an empty vec) or a garbled grid (`append` against the wrong column count). No app test sends `set_index > 0` at all, so routing to a second set of a tab is untested too. Port both tests to `tests/tabs.rs` through `drain_events`.

3. `tests/tabs.rs:42` `rows_land_in_the_tab_that_ran_them_and_the_status_line_follows_them` — the status-line half catches nothing. The session counts the same rows (`app.rs` Rows arm), so `"3 rows…"` is drawn even if `query_status` ignores the tab and reads `session.status`. AC "the status line shows the running tab's status" therefore has no test that fails when it breaks. Use a case where the tab's status and the session's differ. Example: the tab failed `result too large` while the session keeps counting, or a tab status set directly.

4. `tests/tabs.rs:301` `a_result_too_large_fails_the_query_in_its_tab` is `#[ignore]` — AC "an `append` `CapacityError` fails the query in that tab" is never checked in the default run. Nothing in CI fails if `add_rows` stops failing the tab or stops calling `tabs.finish()`. Add a cheap non-ignored test of the routing: a `CapacityError` seam, or a test-only small capacity. Keep the 4 GiB test as the end-to-end check.

5. `src/ui/app/view.rs:52` `show_tab_results` — untested non-drawing helper. On a tab switch it resets `tab`, `widths`, `cell`, `query_sql` and `plan_error`. No test switches tabs and then exports, opens the cell viewer or reads widths. If it breaks, tab B's grid uses tab A's sampled widths and open cell (wrong cell or out of range), or an `INSERT` export from tab B is named after tab A's query. Add: tab A with a set, cell and `query_sql`; switch to tab B with its own set; assert `cell`/`widths` are empty, `query_sql` is `None` and `tab == Set(0)`.

6. `src/ui/app.rs:746`/`:756` (`set_of`/`slot_index` for `ResultsTab::Pinned`) and `export.rs` — untested pure helpers. Exporting, copying or viewing a cell of a pinned slot has no test. A wrong offset (`index` instead of `sets.len() + index`) would export or show the tab's live set instead of the pinned copy, or share widths/cell with set 0. Add one test: pin set 0, run again with a different set 0, select `Pinned(0)`, copy, assert the pinned rows.

7. `tests/tabs.rs:125` `a_pinned_set_stays_a_result_tab_of_its_tab_through_the_next_run` — asserts `pinned.len() == 1` and a `📌 Result 0` label only. It would not catch the pin button pinning a different set than the one on screen, which is the bug its own comment names. There is only one set. Use two sets with `Set(1)` selected and assert the pinned copy's rows.

8. `src/ui/app/run.rs:124` `explain` refusal while another tab runs — no test. The AC refusal is tested only through `run`. Dropping the new `is_running` branch in `explain` would let a plan request start a second query and steal `tabs.running`. Also untested: `run_error` is cleared by the next run that goes through (`run.rs` `self.run_error = None`). Without that, `another query is running` stays red after a successful run.

9. `src/ui/app.rs:718` and `:492` (tabs store failures) — `open_tabs` (`tabs are not shown`) and `save_tabs` (`tabs are not saved`) have no test. Nor does keeping `saved_tabs` unchanged on failure so the next interval retries. The comment on `the_app_starts_with_the_tabs_the_store_saved` (`tests/tabs.rs:230`) promises "an app with no store still has to leave a buffer", but the test only checks the store-present case. Add the no-store and failing-store cases, or drop the claim from the comment.

10. `src/ui/app.rs:420` `finish_tab` — no test sends `QueryDone`/`QueryFailed` while another tab is on screen and then asserts the running tab's own `status` is `Done`/`Failed` and that `tabs.running` is cleared. `finish_query` is only used with the running tab active, and nothing asserts `tab.status`. A bug that writes the status to the active tab passes every test.




