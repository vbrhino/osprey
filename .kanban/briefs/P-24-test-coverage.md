# Review brief P-24 — facet: test-coverage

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

# P-24 review — test-coverage, round 3

Scope: `0e6a8dc..8a0da1e`, checked against the round 2 findings. `cargo fmt --check`, `clippy -D warnings`, `cargo test -q`: green (588 passed, 4 ignored in the lib target).

## Round 2 findings

| # | Status |
|---|--------|
| 1 CapacityError only in an ignored test | **not fixed**: `tests/tabs.rs:993` is still the only check and still `#[ignore]` |
| 2 session row count untested | fixed: `the_status_line_falls_back_to_the_session…` now streams real `Rows` after the close and expects `7 rows…`. It fails if the arm stops counting, or counts only what the tab took. |
| 3 same-title tabs | fixed: `ShownTab` is now address + tab count. `closing_a_tab_under_another_of_the_same_title…` covers the collision, and `renaming_the_tab_on_screen_keeps_its_results_area` pins the rename case. |

## Findings

1. `src/ui/app.rs:405-412` / `tests/tabs.rs:993` — open since round 1 (#4). The AC "an `append` `CapacityError` fails the query in that tab (`result too large`)" has no test in the default run. Removing `tab.status = Failed(..)`, `session.status = Failed(..)` or `self.tabs.finish()` from that branch fails nothing in `cargo test`. Add one non-ignored test that reaches the branch cheaply, e.g. a `#[cfg(test)]` capacity limit on `ResultSet` or a seam around `append`. Keep the 4 GiB test as the end-to-end check.

2. `src/ui/app/view.rs:52-57` (`ShownTab { address, tabs }`) — new code from the fix, and the change it causes is untested. Closing a tab to the right of the tab on screen keeps the screen tab's address but changes the tab count. The tab on screen therefore loses its own results area: `tab` jumps to `Set(0)`, the open cell and sampled widths go, and `query_sql` becomes `None`. The effect is the same kind as the rename reset that round 3 removed, but this one comes from closing another tab. No test closes a tab other than the one on screen. Decide whether that reset is intended. Pin it with a test either way: assert the results area is kept, or assert the reset if it is deliberate. Non-blocking alone.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
