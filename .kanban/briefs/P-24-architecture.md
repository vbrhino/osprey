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

# P-24 review — architecture, round 3

Checked commit `8a0da1e` against the round 2 findings. `cargo fmt --check`, clippy (`-D warnings`) and `cargo test` all pass (588 passed). Scope is unchanged: `app.rs`, its `app/` submodules and tests.

## Round 2 findings

- **Rename reset the results area: fixed.** The app now recognises the tab on screen by its address and the number of tabs (`ShownTab`, `app.rs:735`), no longer by its title. The new test `renaming_the_tab_on_screen_keeps_its_results_area` covers it. Closing the tab on screen is still detected even when another tab has the same title; the new test `closing_a_tab_under_another_of_the_same_title_gives_the_survivor_its_own_results` covers that.
- **Running row count (non-blocking note): addressed.** The app now counts by the reducer's own rule (latest query, still running), reading the count before the chunk moves into the tab (`app.rs:296-301`). There is no copy, and the rule matches `Session::accepts`.

## New, non-blocking

- `src/ui/app/view.rs:55` — `show_tab_results` calls `self.tabs.saved().len()` every frame. `saved()` clones the title and SQL of every tab, so each frame allocates in proportion to all open buffers just to read a count. Round 1 suggested this check, so it does not block. A tab count from `Tabs` would avoid the copy, but `Tabs`' API is fixed and has none.
- Because the tab count is now part of the identity, closing *another* tab also resets the results area of the tab on screen: it returns to `Result 1`, closes the cell viewer, and clears `query_sql` until the next run. Closing a tab before the one on screen already did this in round 1, because the address moved. This is a side effect of a change to the tab strip, not of a label change, so it does not block.

VERDICT: accept

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
