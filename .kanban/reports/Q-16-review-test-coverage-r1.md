# Q-16 review — test-coverage, round 1

`cargo test -q`: 763 passed. Sort order (folders, environment then name) is covered by `profiles.rs` tests of `grouped`; not a gap.

## Findings

1. src/ui/conn_tree.rs:167-175 (`show_profile` click branch) — no test that a click on the name or arrow of an OPEN profile asks nothing. `!open &&` could be dropped and every test stays green (the double-click test only checks `connects()` empty after the second click, not after the first, and `a_profile_without_a_connection…` is closed). Effect: clicking to collapse an open tree would reconnect every time. Add: open link, click name/arrow, assert `connects()` empty.
2. src/ui/conn_tree.rs:111-119 / 331 — folder collapse/expand untested (AC "folders (collapsible)"). Removing `CollapsingHeader` for a flat label, or `default_open(true)`, fails nothing. Add: click folder header, assert member names no longer painted; click again, painted.
3. src/ui/conn_tree.rs:134-146 — environment pill untested (AC "environment pill"). Dropping `theme::pill(...)` fails nothing; the row test checks lock, plugs and dots only. Assert `Environment::label()` text is painted per row.
4. src/ui/conn_tree.rs:213-235 (`profile_menu`) — right-click test clicks only Delete and Disconnect. New query, Connect, Edit, Duplicate are asserted present but never mapped to their action. Swapping Edit/Duplicate (or Connect/NewQuery) passes. Click each entry and assert its `TreeAction` + id.
5. src/ui/conn_tree.rs:104-108 — folder with empty `folder` string (label `NO_FOLDER`): no test that its menu asks `New { folder: "" }` rather than the label "(no folder)". Test only uses "clients".
6. src/ui/conn_tree.rs:293-302 (`named`/`starts_with`) — only prefix filters are tested ("ORDER", "beta", "cache"). The substring-anywhere branch (`char_indices` loop, e.g. "dev" in "orders dev") and a filter longer than the name are untested; replacing with `starts_with` alone passes. Add a mid-name case.
7. src/ui/conn_tree.rs:~305 `connection_arrived` — "collapsed by the user stays collapsed" (the doc comment's second promise) is untested; only the arrival-opens case is. A version that forces open every frame while connected passes. Add: arrive, click arrow to collapse, next frame no "Databases".
8. Double-click on a CLOSED profile untested: AC says double-click returns `NewQuery(id)` regardless of connection; test only covers open. Minor.

## Not findings
- `a_frame_without_a_press…`, `a_profile_the_store_has_no_row…`, filter-box and wrapping tests each catch a distinct plausible bug.

VERDICT: rework

KANBAN-DONE Q-16
