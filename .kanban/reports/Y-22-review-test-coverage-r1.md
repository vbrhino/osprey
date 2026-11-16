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

KANBAN-DONE Y-22
