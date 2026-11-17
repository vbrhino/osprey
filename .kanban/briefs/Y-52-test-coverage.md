# Review brief Y-52 — facet: test-coverage

You review ONE facet of card Y-52. You do not fix anything; you do not commit.

## The card
## Story

As a user with many tabs and connections, I want the tab bar to cost a lookup per tab, not a scan and two string copies, so that frames stay flat.

## Scope

- `TabOwner` borrows from the profile (`&str`), no `String` clone per tab per frame
- profiles found by id through a map rebuilt when the profiles change, not `iter().find` per tab
- the folder list of the bar is computed when tabs or profiles change, not sorted per frame

## Out of scope

- tab bar look (Y-22 stays)

## Acceptance criteria

- [ ] perf: 50 tabs and 1 000 profiles, frame p95 ≤ 1 ms
- [ ] the Y-22 tab bar tests pass unedited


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

# Y-52 review — test-coverage (r1)

Ran: `cargo test -q` passes. fmt/clippy not run.

## Findings

1. src/ui/tabs.rs `Bar::refresh` (tab-staleness check, ~l.431-440) — no test fails if the `bound` comparison is weakened to the length only, or dropped. Only profile-side invalidation is tested (`the_bar_lists_the_folders_of_the_connections_it_is_shown`). The tab-side path is untested: a tab rebound `None → Some(id)` (real path: `connection.rs:266`) with an unchanged tab count, a tab closed and another opened (same count), and a tab opened onto a new folder. A stale `folders`/`unbound` leaves the new folder or `No connection` row missing, so its tab is unreachable. Add a test that draws a frame and mutates `tabs.active().profile_id` (or opens or closes tabs) with no profile change. It should assert the folder row follows on the next frame.
2. src/ui/tabs.rs `Bar::refresh` (`self.count != profiles.len()`) — no test fails if the `count` half of `profiles_are_new` is removed. The one rebuild test bumps `revision` with the same count. Add a case that grows or shrinks the profile list at the same revision, or drop `count` as redundant if `revision` always moves with the list.
3. src/ui/tabs.rs `Bar::refresh` (`folders.sort_by_key` + `dedup_by`) — the folder order and the dedup are covered only by the unedited Y-22 tests. The Y-22 tests are exempt from change, but nothing here pins "several tabs of one folder give one row" or the sort order against the new index-based path. Add one test: tabs on PROFILE+OTHER (both folder A) and THIRD (B), with a folderless tab, asserting the exact folder row order once.
4. examples/perf_load.rs `idle_tab_bar` (~l.632) — the acceptance criterion "p95 ≤ 1 ms at 50 tabs / 1 000 profiles" is only reported (`over` flag in the JSON). No test or assert fails on it. The `mod tests` there only pin the scenario list and the `frame_line` shape. This matches the existing perf style, so it is acceptable. It still means a regression to a per-frame scan is caught only by a human or CI reading `over`. No other test checks that the bar does not rebuild on an idle frame. Add a cheap deterministic guard: a unit test that `Bar::refresh` leaves `by_id`/`folders` untouched on an unchanged second call, for example by emptying `by_id` after the first frame and asserting it is still empty after an idle frame.

## Judged as sound

- `a_tab_bound_to_a_connection_the_app_no_longer_has_...` catches an `unbound` check that ignores ids missing from `by_id`.
- `the_bar_lists_the_folders_of_the_connections_it_is_shown` catches a `revision` that is ignored.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
