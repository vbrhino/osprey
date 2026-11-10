# Review brief P-24 — facet: architecture

You review ONE facet of card P-24. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want tabs in the editor area, results that stay with their tab, pinned sets, and my tabs back after a restart.

## Scope

- `src/ui/app.rs`: tabs wiring, tests
- `src/ui/session.rs`: remove `sets`; `Rows` only adds to the running row count; `ResultStarted` no-op for the session

## Out of scope

- anything else in session.rs

## Acceptance criteria

- [ ] `Rows`/`ResultStarted` go to `tabs.running(query_id)`; a tab that is gone drops them; an `append` `CapacityError` fails the query in that tab (`result too large`)
- [ ] the session keeps `query_id`, `status`, `server`, `context`; the status line shows the running tab's status
- [ ] each tab shows its own result tabs, plan tab and pinned sets (pinned as extra result tabs with a 📌 and a close button)
- [ ] a `Definition` answer opens in a new tab titled after the object
- [ ] tabs are saved (`save_tabs`) on exit and every 30 s when changed; restored on start
- [ ] a run is refused while another tab runs (status: `another query is running`)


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

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
