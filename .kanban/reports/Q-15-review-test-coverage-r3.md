# Q-15 review — test coverage (r3)

Scope: `git diff build...HEAD`, focus `6c5630d..HEAD` (r2 fixes, tests only). `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (795 passed, 5 ignored; integration 2 passed, 43 ignored).

r2 findings closed:
- r2-1: `panels::a_background_connection_says_nothing_in_the_status_line`.
  - `UseFailed`: the shown connection's failure is on the status line, the background connection's is not.
  - `Connected` from the background does not wipe the shown connection's `use_error`.
- r2-1: `panels::a_background_connection_keeps_its_store_failures_to_itself`.
  - The `settings_error` and `favorites_error` guards, background versus shown.
  - Each has a positive control, so neither test passes because nothing fires.
  - `load_confirm_writes` writes `settings_error` in one guarded statement (`run.rs:113`), so this test also covers the clear path.
- r2-2: the gate test ticks the override on 58 and asserts it survives answering 57's question. That catches an answer that spends every link's override.

## Findings

1. `src/ui/app/panels.rs:66-68` (non-blocking): the guard on clearing `favorites_error` after a successful read in the background has no test. In `a_background_connection_keeps_its_store_failures_to_itself` the favorites table is gone for every connection, so a background read never succeeds. Mutation: drop `if self.is_active(profile_id)` around `self.favorites_error = None`. The suite passes, and a background connection that reads its stars wipes the "favorites are not shown" on screen. Narrow (needs a per-server store failure), so not blocking. To cover it: make the favorites read fail for only one server, or show the shown connection's error first, then send the background `ContextChanged` and assert the error stays.

VERDICT: accept
KANBAN-DONE Q-15
