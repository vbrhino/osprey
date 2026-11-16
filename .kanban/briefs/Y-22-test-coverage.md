# Review brief Y-22 — facet: test-coverage

You review ONE facet of card Y-22. You do not fix anything; you do not commit.

## The card
## Story

As a user with tabs open on several clients and environments, I want the tab bar grouped as folder, then environment, then tabs, and the environment I work in shown unmistakably, so that I find my tab and never mistake production for test.

## Scope

- `Tabs::show_bar` draws three rows: folders, environments of the chosen folder, tabs of the chosen folder + environment
- an environment band: a full-width strip under the bar in the environment colour of the shown tab, with its label
- per (folder, environment) the last shown tab is remembered for the session

## Out of scope

- reordering tabs by drag
- saving the grouping or the remembered tab across restarts (tab order and binding are saved as now)
- changing the connection tree

## Acceptance criteria

- [ ] kittest: tabs bound to profiles in folders `A` (Test, Production) and `B` (Test) plus one unbound tab: row 1 shows `A`, `B`, `No connection`; with a tab of `A`/Production shown, row 2 shows `Test` and `Production` pills of folder A, and row 3 shows only the tabs of A/Production
- [ ] kittest: clicking folder `B` shows the last shown tab of B (else its first); clicking the `Test` pill of A shows the last shown tab of A/Test
- [ ] kittest: the shown tab's environment colours the band under the bar (`environment_color`), and the band names it (e.g. `PRODUCTION · <profile name>`); an unbound tab shows no band and no environment row
- [ ] each tab in row 3 starts with the kind glyph of its profile (Y-19 map), then the colour dot and title as now; close, rename, spinner and `+` work as before (existing tab tests pass unedited, or with only the row lookup adapted)
- [ ] a profile without a folder groups under `(no folder)`, the name the connection tree uses
- [ ] closing the last tab of an environment or folder removes that pill and shows the tab `Tabs::close` picks, as now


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

# Y-22 review — test-coverage, round 1

Tests run: `cargo test -q` green.

## Findings

1. src/ui/tabs.rs (tests, `the_rows_list_the_folders_and_environments_of_the_shown_tab_and_only_its_tabs`) — row 2 is never checked to hold only the shown folder's environments. Fixture has A{Test,Prod} and B{Test}: the `other.folder == owner.folder` filter in `show_bar` can be dropped and every assertion still passes (B/Test is also in A). Needs a fixture where another folder holds an environment the shown folder lacks (e.g. B/Staging) and an assertion that its pill is absent. Matters: AC "row 2 shows the pills of folder A".
2. src/ui/tabs.rs — closing the last tab of a *folder* (AC 6, second half) is untested; only the environment case is. A bug that leaves the folder pill, or leaves the bar on the closed tab's group, passes.
3. src/ui/tabs.rs — remembered tab after the remembered tab closes: `shown_in` holds a stale id; `tab_in` must fall back to the group's first tab. No test closes a remembered tab and then clicks back to the group. Plausible bug: click does nothing or selects a wrong tab.
4. src/ui/tabs.rs — `clicking_a_folder_...` only checks folders with a single environment. A folder click on A (Prod + Test tabs) must come back to the last shown tab of A across environments (`(folder, None)` entry). Not covered; the `(chosen.0, None)` insert could be removed unnoticed.
5. src/ui/tabs.rs — AC 3 "unbound tab shows no environment row" is asserted by text absence of `prod`/`tst` only; a tab titled differently is fine, but the test would also pass if the row exists with no pills. Weak, low priority.
6. src/ui/tabs.rs — `the_band_under_the_bar_...` and `the_bar_names_the_environment_...` (app test) overlap on band colour + name. The app test adds the panel-width check; the tabs-level width assertion `> 700.0` duplicates it. Minor duplication.
7. src/ui/tabs.rs — `a_tab_of_a_profile_without_a_folder_groups_under_no_folder` asserts `(no folder)` is drawn but not that it is the same string the connection tree uses; the two constants (`NO_FOLDER` here, tree's literal) can drift. Share the constant or assert against the tree's.
8. src/ui/tabs.rs — AC 1 asserts row 1 with a tab of A shown; no test with the unbound tab shown asserts `No connection` pill is selected / other folders still listed.

## Covered
Row grouping and order, folder click remember/first, environment pill remember/first, kind glyph, no-folder, env-pill removal on close, band colour/name/none for unbound, dot colours, pill_selected styling, UAT helper.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
