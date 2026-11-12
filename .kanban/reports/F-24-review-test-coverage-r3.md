# F-24 review — test-coverage (r3)

`cargo test -q`: all pass.

## r2 blocker
- Own session "never offered" — fixed. `kill_link` now fills `GridLink.skip` with rows where `is_me = 1`; `show_grid` leaves the entry out for them. `the_menu_of_the_apps_own_session_offers_no_kill` right-clicks the `54` cell, asserts the menu is open ("Copy as" present) and that `Kill session…` is absent. It fails if the entry is offered on the own row; the open-menu check keeps it from passing on a closed menu. The positive case on row 53 stays covered by the menu-click test.

## New defects from the fix
None found. `skip: Vec::new()` added to the existing `GridLink` literals.

Low-priority items from r1/r2 (`kill_link`/`target_of` edge cases, blocked/running early returns) unchanged and not blockers.

VERDICT: accept
KANBAN-DONE F-24
