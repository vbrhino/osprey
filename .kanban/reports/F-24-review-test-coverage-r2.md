# F-24 review — test-coverage (r2)

`cargo test -q`: 1361 passed.

## r1 status
1. Own session "never offered" — NOT fixed. `kill_link` (`src/ui/app/kill.rs:33`) is still row-independent, so the menu offers `Kill session…` on the own row. `the_apps_own_session_is_never_killed` (`tests/kill.rs`) still only checks the refusal after a direct `kill_session` call. Nothing fails if the entry is offered on the own row, which is what the AC forbids.
2. Menu click path — fixed. `clicking_kill_in_the_session_menu_asks_about_that_session_in_a_query_tab` right-clicks the `session` cell, clicks the entry and reaches the question; `is_kill_entry` dispatch by label identity.
3. `kill_link` helper — not fixed, no direct test (set without `is_me`/`session` gets no entry). Low priority; the menu test covers the positive case only.
4. Dialog content — fixed: the menu test asserts session, login, host, open transactions, statement. `target_of` edge cases (non-numeric id, truncation, missing statement) still untested; low priority.
5. blocked / refused_while_running — unchanged, low priority.
6. Own tab — fixed: asserts the active tab title is `KILL 53` after Confirm.

## Remaining blocker
- `src/ui/app/kill.rs:33` + `src/ui/app/tests/kill.rs` (own-session test) — AC 2 says "never offered"; offer is unconditional per row and untested. Make the menu row-aware (or otherwise drop the entry on `is_me = 1`) and add a test that right-clicking the own `session` cell lists no `Kill session…`; or have the card owner explicitly accept refusal-on-click as the reading of the AC.

VERDICT: rework
KANBAN-DONE F-24
