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


## Rework round 3: fix these review findings (your code is on this branch)

### architecture
# P-24 review — architecture, round 2

Checked commit `0e6a8dc` against the three round 1 findings. `cargo fmt --check`, clippy (`-D warnings`) and `cargo test` all pass (586 passed). Scope is still limited to `app.rs`, its `app/` submodules and tests, and `session.rs`.

## Round 1 findings

- **Tabs identified by address: fixed, but the fix breaks rename.** The crash and wrong columns are gone. `ensure_widths` and `show_slot` (`view.rs`) now resample or fall back whenever the widths' column count differs from the set's. Default titles are unique, so closing the tab on screen also resets its state. The test `closing_the_tab_on_screen_gives_the_tab_that_takes_its_place_its_own_results` covers this.
- **Chunk cloned for the session's row count: fixed.** The count now comes from what the tab took (`app.rs:292`), and the chunk is no longer copied.
- **Session status written by both the reducer and the app: unchanged.** Round 1 noted this without asking for a change. The app now also writes the running row count, so the next item covers it.

## New defects from the fix

- `src/ui/app.rs:731` (`ShownTab { address, title }`) + `src/ui/app/view.rs:53-63` (`show_tab_results`): the tab's title is now part of how the app recognises the tab on screen. Renaming that tab (double-click in the strip; `Tabs::show_bar` writes `tab.title`) therefore counts as a different tab, and the results area is reset:
  - it jumps back to `Result 1`, away from Plan or a pinned set;
  - the open cell viewer closes;
  - the sampled widths are dropped;
  - `query_sql` becomes `None`, so an `INSERT` export of that tab's own result uses the default table name instead of the one in its `SELECT`.

  Why it matters: renaming is a pure label change, but it now throws away state the tab still owns. The query's script cannot come back until the tab runs again.

  Fix: leave the title out of the identity. With the column-count guard in place, the address alone is safe for widths. The close case then needs its own detection that does not depend on the label.

  Test: rename the tab on screen while it has a result, then check that `tab`, `cell` and `query_sql` survive.
- `src/ui/app.rs:292-295`: the app now adds the running row count to `session.status` itself. `Session::apply`'s `Rows` branch still holds that logic (the card scope says "`Rows` only adds to the running row count"), but the app never calls it. The reducer's `Rows` handling is now dead code in production, and its tests check a path the app does not take. The two rules have already drifted apart:
  - the app ignores `accepts(query_id)` and adds to whatever query the session is running;
  - a chunk for a tab that has been closed is not counted by the app, but would be by the reducer.

  Why it matters: the card puts the row count in the session's reducer; logic living in two places defeats that.

  Fix: route the count through `Session::apply` without a copy. Pass `Event::Rows` with the chunk *after* the tab has taken it, by checking `row_count()` first and moving the chunk into the tab only after `apply`. Or drop the `Rows` branch from the reducer, which would be a scope decision for the overseer.




### code-guidelines
# P-24 review — code-guidelines (r2)

fmt and clippy clean; no `#[allow]`.

## r1 findings

1. Chunk clone for the count — fixed. `add_rows` returns the rows taken and the app adds them to the session; a stale or dropped chunk returns 0.
2. Tab identity — NOT fixed. `ShownTab` is still `ptr::from_ref(tab).addr()` plus the title.
   - Closing a tab before the active one moves the surviving tab's address, so its tab/widths/cell/script reset.
   - Close + add can give a new tab the same address and the same `Query N` title (`default_title` takes the lowest free N), so it inherits the old state.
   - New: `shown_tab` clones the title `String` every frame (`show_tab_results`) and on every `Plan` event.
   - Fix: a `u64` id on `Tab`, issued by `Tabs`, compared instead.
3. `&mut Tab` helpers — partly fixed. `set_of`, `slot_index` and `slot_count` take `&Tab` and the `Plan` arm is documented. Read-only paths (`show_status`, `query_status`, `show_result_menus`, `copy_set`) still need `&mut self` because `Tabs::active`/`running` return `&mut`. Not blocking.
4. `streaming` — fixed (`.filter`).
5. Duplicate run guard — fixed (`refused_while_running`).
6. `result_slots` per-frame allocation — unchanged, low priority, not blocking.

## Verdict





### test-coverage
# P-24 review — test-coverage, round 2

Scope: `58dd24e..0e6a8dc`, checked against the round 1 findings. `cargo fmt --check`, `clippy -D warnings`, `cargo test -q`: green (586 passed, 4 ignored in the lib target).

## Round 1 findings

| # | Status |
|---|--------|
| 1 end_running_tab | fixed: `disconnecting_ends_the_query_in_the_tab_that_ran_it`, `a_stopped_database_thread_ends_the_query_in_flight` |
| 2 gaps / own columns | fixed: `a_set_announced_past_…`, `a_chunk_that_arrived_without_…`; `set_index 1` covered by `pinning_keeps_the_set_on_screen…` |
| 3 status line tab vs session | fixed: session forced to 99; plus `the_status_line_falls_back_to_the_session…` |
| 4 CapacityError only in an ignored test | **not fixed**, see below |
| 5 show_tab_results | fixed: `switching_tabs_retires_…`, `closing_the_tab_on_screen_gives_…` |
| 6 Pinned slot helpers | fixed: `copying_from_a_pinned_result_tab…`, `the_viewer_of_a_pinned_result_tab…` |
| 7 pin the set on screen | fixed: `pinning_keeps_the_set_on_screen_and_not_the_first_of_the_tab` |
| 8 explain refusal / run_error cleared | fixed: three tests, including the gate path |
| 9 tabs store failures, no store | fixed: three tests; comment corrected |
| 10 finish_tab off screen | fixed: done and failed variants |

## Findings

1. `src/ui/app.rs:402` / `tests/tabs.rs:845` — round 1 #4 is unfixed. The only test of the AC "an `append` `CapacityError` fails the query in that tab (`result too large`)" is still `#[ignore]`. The default run never checks it, so dropping the `tab.status = Failed`, the `session.status = Failed` or the `tabs.finish()` in that branch fails no test. Add a cheap non-ignored check: a test-only capacity seam on `ResultSet::append`, or a factored `fn fail_too_large(&mut self, …)` driven directly.

2. `src/ui/app.rs:292-295` — new code from the fix has no test. The Rows arm now adds `add_rows`' return to `session.status` itself, instead of `Session::apply`. Every app test that reads the session count sets it by hand (`tabs.rs:72`, `:104`). If the arm stops adding, or adds the chunk size where the tab dropped the rows (closed tab: `add_rows` returns 0), no test fails. The count shows exactly when no tab runs the query, as in `the_status_line_falls_back_to_the_session…`. Drive that test with real `Rows` after the close and assert the session count, instead of writing `Running { rows: 99 }`.

3. `src/ui/app.rs:731` `ShownTab` (address + title) and `view.rs:102`/`:330` widths column-count guard — new code from the fix. Tests cover only tabs with different titles (`Query 1` vs `Query 2`). Two tabs can share a title: two `Definition` answers for one object both get `orders`, and rename is free. Closing one moves the other into the same address with the same title, so `show_tab_results` keeps the old `tab`, `cell` and `query_sql`. The new `fits` guard in `ensure_widths` and the matching guard in `show_slot` exist for exactly this case, and nothing exercises them. Removing either guard passes every test. Add a closing test with two same-titled tabs and different column counts. Assert the survivor's widths match its columns and `query_sql` is not the closed tab's. If `query_sql`/`cell` do survive, that is a defect in the fix, not only a missing test.




