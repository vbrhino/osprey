# Review brief F-15 — facet: test-coverage

You review ONE facet of card F-15. You do not fix anything; you do not commit.

## The card
## Story

As a developer, I want logical reads and CPU per table after a run, so that tuning shows its effect.

## Scope

- editor toggle `IO/Time`: sends `SET STATISTICS IO, TIME ON` with the run; info messages parsed into a per-statement table with totals

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] a two-table join shows two rows plus totals (parser tested on English messages)
- [ ] raw messages stay available; non-English messages fall back to raw text
- [ ] toggle off sends no `SET`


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

# F-15 review — test-coverage (r3)

`cargo test -q`: green. Changes since r2 (822067a), both tests only:

- #3 FIXED — `statistics_of_a_tab_off_screen_leave_the_results_view_alone`: new active tab, event for the first tab's query; asserts `app.tab` unchanged, active tab's messages empty, messages land on tab 0. Fails if the `on_screen` check is dropped or messages go to the active tab.
- #8 FIXED — `info_messages_stop_at_the_byte_limit`: exact-fit kept, overflow dropped, later fitting message kept. Catches flipped bound and missing `bytes +=`.
- #7 remains minor, non-blocking.

No new defects.

VERDICT: accept

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
