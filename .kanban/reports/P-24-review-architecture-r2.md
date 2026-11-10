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

VERDICT: rework
KANBAN-DONE P-24
