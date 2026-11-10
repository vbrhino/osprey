# P-24 implement — round 3

Branch `kanban/P-24`, commit `8a0da1e` (on `0e6a8dc`, `58dd24e`). Worktree
`/Users/rhino/Work/.worktrees/mssql-ui/P-24`. Nothing pushed.

## What changed

### architecture, r2 — renaming the tab on screen reset its results area

`src/ui/app.rs`, `src/ui/app/view.rs`: the title is out of the tab identity again. `ShownTab` is
`{ address, tabs }` — where the tab sits in `Tabs`' list, and how many tabs the list holds — so a
rename is a label change and nothing else: the selected result tab (a pinned set or the plan tab),
the open cell, the sampled widths and `query_sql` all survive it. The close case is detected by the
tab count, which does not depend on the label: closing the tab on screen moves the survivor into
its address, and the strip then holds one tab fewer.

`show_plans` compares plain addresses (`tab_address`), so no title is cloned there, and no title is
cloned per frame either.

- Price, stated plainly: `show_tab_results` reads `Tabs::saved()` for its length once per repaint.
  `Tabs` has no count accessor and adding one is outside this card's boundaries. It is per repaint,
  not per row, and of the same class as the per-frame label list the code-guidelines review already
  accepted for `result_slots`.
- Residual, stated plainly: closing the *only* tab leaves a fresh tab at the same address with the
  same count, so the state is not retired there. That tab has no sets, so nothing is drawn from the
  old state and no export menu is offered.

### architecture, r2 — the session's row count in two places

`src/ui/app.rs`: the `Event::Rows` arm now counts by the reducer's own rule — `query_id ==
session.query_id && session.is_running()` — taken from the chunk before it moves into the tab. Both
drifts the review named are gone: a chunk whose tab the user closed is counted (as the reducer
would), and a chunk of a query the session no longer runs is counted nowhere. `add_rows` no longer
returns a count.

Why the count still does not go *through* `Session::apply`: `apply` takes the `Event` by value and
its `Rows` branch consumes the `ResultSet`, so the app can only hand it the chunk by copying it —
which is round 1's finding 1 — or hand it something else, which would change `Session`'s fixed
signature. Dropping the reducer's `Rows` branch is the other way to have one writer; the card's
Scope says `Rows` "only adds to the running row count" in `session.rs`, so that is an overseer
decision, not mine. The app's line is now the reducer's rule verbatim, and a test drives it.

### test-coverage, r2

`src/ui/app/tests/tabs.rs`, 2 tests added and 1 rewritten (588 passed, was 586):

- `renaming_the_tab_on_screen_keeps_its_results_area` — a tab with a result, its pinned set
  selected, a cell open and its script known: after the title changes, the pinned slot is still on
  screen, the cell is still open, the widths are still sampled and `query_sql` is still the query's.
- `closing_a_tab_under_another_of_the_same_title_gives_the_survivor_its_own_results` — the case the
  review asked for: two tabs both titled `orders`, the one on screen with a 3-column set, the other
  with a 2-column set; closing the one on screen moves the survivor to its address under the same
  title, and the results area starts at its own first set, sampled for its own two columns, with
  the closed tab's script and cell gone.
- `the_status_line_falls_back_to_the_session_while_no_tab_runs_the_query` — rewritten to drive real
  `Rows` instead of writing `Status::Running { rows: 99 }` by hand: 3 rows before the tab is closed
  and 4 after, and the line says `7 rows…`, which is the session counting a chunk the tab never
  took.
- The `99 rows…` forcing stays in `rows_land_in_the_tab_that_ran_them_and_the_status_line_follows_them`:
  that test is about which status is shown, not about who counts.

Mutation-checked: putting the label back into the identity fails the rename test; dropping the tab
count from it fails the same-title close test; removing the session's row count fails the fallback
test; the r2 mutations (address-only identity, `end_running_tab` dropped, status read from the
session, `finish_tab` on the active tab, gap fill, own-columns branch, pinned slot offset, pin
index, `explain` refusal, tabs-store errors) still fail their tests.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Clean. lib: `588 passed; 0 failed; 4 ignored`. live: `43 ignored`. integration: `2 passed`.

## Left open

- **`result too large` (test-coverage r2 #1) is still only covered by the `#[ignore]`d 4 GiB test.**
  `ResultSet::append` decides on `self.text.len() + other.text.len()` against `u32::MAX`, so
  reaching it needs 4 GiB of written cell text — there is no cheap input that triggers it. The two
  ways to get a non-ignored check both break a constraint of this card: a capacity seam on
  `ResultSet::append` is in `src/model/result.rs`, outside the brief's boundaries
  (`src/ui/app.rs`, `src/ui/session.rs`), and driving a factored `fail_too_large` directly is a test
  of a private helper, which the brief's standards forbid. Over the overseer: either widen the
  boundaries for a model seam, or accept the ignored end-to-end test.
- **The widths guards (`ensure_widths`'s `fits`, `show_slot`'s column-count check) are now
  unreachable defence.** With the tab count in the identity, no reachable path leaves a slot holding
  a sample of another column count, so removing either guard fails no test — the review is right
  that they are unexercised. They are kept as the invariant that stops `show_grid`'s
  `debug_assert_eq!(widths.len(), rs.columns().len())` from ever firing; a test for them would have
  to drive a protocol the worker does not produce.
- **`query_sql` is retired when the user switches tabs**, so an `INSERT` export from a tab switched
  back to names `[dbo].[export]` until that tab runs again. Renaming no longer costs it.
- **The editor's cursor is one egui id for every tab** (`EDITOR_ID` in `src/ui/app.rs`): a
  quick-search insertion after a tab switch can land where the previous tab's buffer had its cursor.
  The fix is a per-tab editor id in `src/ui/editor.rs`, outside this card's scope.
- **For P-31:** `session.status` has two writers — `Session::apply` and the app's row counting plus
  the `result too large` failure in `add_rows`. The app now applies the reducer's rule verbatim; a
  change to that rule has to be made in both places, or the reducer's `Rows` branch dropped by
  overseer decision.

KANBAN-DONE P-24
