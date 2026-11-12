# F-24 implement r3

## Changed
- `src/ui/grid.rs`: `GridLink` gets `skip: Vec<usize>` (source rows whose menus leave the entry out); the cell menu honours it. **Outside the card boundary** (`src/ui/app/**`): the grid had no per-row filter, and the r2 test-coverage blocker (AC 2 "never offered") cannot be met without one. One field, one condition; grid tests updated with `skip: Vec::new()`.
- `src/ui/app/kill.rs`: `kill_link` skips the rows whose `is_me` is `1`.
- `src/ui/app/follow.rs`: FK links pass `skip: Vec::new()`.
- `src/ui/app/tests/kill.rs`: `the_menu_of_the_apps_own_session_offers_no_kill` right-clicks the own row's `session` cell (54), asserts the menu is open (`Copy as`) and lists no `Kill session…`. Checked it fails with the grid's skip condition disabled.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (lib: 1362 passed).

## Open
- Boundary deviation in `src/ui/grid.rs` (above): overseer to accept.
- r2 low-priority items (`target_of` edge cases, blocked/running paths) unchanged.

KANBAN-DONE F-24
