# F-24 review — test-coverage (r1)

`cargo test -q`: 1360 passed. 4 new tests in `src/ui/app/tests/kill.rs`.

## Findings

1. `src/ui/app/tests/kill.rs:84` (`the_apps_own_session_is_never_killed`) — AC "never offered for the app's own session" is tested only as a refusal after `kill_session` is called directly. `kill_link` (`kill.rs:33`) is row-independent, so the menu still offers `Kill session…` on the own row. No test checks the offer, so a menu that offers it on the own row passes. Needs a test of what the menu lists per row, or a row-aware `kill_link`/menu plus that test.
2. `src/ui/app/follow.rs:98` — the real entry path (menu click → `link == follows.targets.len()` → `kill_session`) has no test. Every test calls `kill_session` directly. An off-by-one against `follows.grid` order (view.rs:859 extends after the FK links), or a kill entry that opens a foreign-key follow, would pass all four tests. Needs a test that clicks the kill entry (with and without FK entries) and reaches the question.
3. `src/ui/app/kill.rs:33` `kill_link` — pure helper, untested. Missing: a set without `is_me` or `session` gets no entry; a set with both gets one anchored on the `session` column. Without this, the entry could leak into every result or never appear.
4. `src/ui/app/kill.rs:48` `target_of` — pure helper, untested for edge cases: non-numeric `session`, missing `statement_text` ("(none running)"), a statement over 400 chars (truncation), `is_me` of "0"/missing. Scope names the dialog content (session, login, host, open transactions, statement), yet no test asserts the question text. `the_override_unlocks_one_kill…` (kill.rs:67) says "naming the session" but never reads `confirm.dialog.reason`; dropping login/host/open_tx from the text passes.
5. `src/ui/app/tests/kill.rs:61` — the read-only refusal is tested only with the override off. The ordering "own session before read-only" and the `blocked`/`refused_while_running` early returns are untested (a kill during a running query or open question). Low priority.
6. `src/ui/app/tests/kill.rs:76` — after `finish_query`, the tail asserts only that the override is spent. It does not assert that the kill ran in its own tab (`send_kill`) and left the Activity tab intact, which the doc comment promises and the verbatim-error AC relies on.

Covered and sound: read-only without override refused (no confirm, no run); override sent once with `allow_write=true` and spent; permission error surfaced verbatim; non-read-only sends `allow_write=false`.

VERDICT: rework
KANBAN-DONE F-24
