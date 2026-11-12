# F-24 implement r2

## Changed
- `src/ui/app/follow.rs`: reverted to the pre-F-24 state (kill no longer smuggled through `follow_link`; it was unreachable on non-table tabs).
- `src/ui/app/kill.rs`: `grid_links` (FK entries + kill entry, shared by drawing and dispatch), `is_kill_entry` (identified by label, not index); `target_of` borrows `&str` instead of allocating.
- `src/ui/app/view.rs`: draws `grid_links`; `GridAction::Follow` for the kill entry goes to `kill_session` before `follow_link`.
- `src/ui/app/tests/kill.rs`: new test goes through the real menu (right-click `session` cell → `Kill session…`) in a free-query tab and asserts the question names session, login, host, open transactions, statement; the override test also asserts the kill gets its own `KILL 53` tab.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1361 passed).

## Open
- Own-session row still shows the entry (refused after click, no dialog): `GridLink` has no per-row filter and `src/ui/grid.rs` is outside the boundaries. Needs the overseer: allow a row filter in grid.rs, or accept.
- `kill_session` repeats the blocked/running/read-only preamble of `run`; the architecture names no shared entry.

KANBAN-DONE F-24
