# F-24 review — architecture, round 2

fmt, clippy `-D warnings` clean; kill tests pass.

1. Unreachable entry — fixed. `view.rs` dispatches `GridAction::Follow` to `kill_session` via `is_kill_entry` before `follow_link`; no table-tab dependency. New test `clicking_kill_in_the_session_menu_asks_about_that_session_in_a_query_tab` covers a query tab.
2. Positional coupling — fixed. `follow.rs` back to unchanged; `grid_links` builds the list in one place and `is_kill_entry` resolves the same list by label, so dispatch and drawing cannot drift. No new defect.
3. Entry on own-session row — unchanged, still refused after click (grid cannot hide per row inside the card boundary). Not re-raised: previously flagged as an overseer-level AC note, no code change expected here.
4/5. Low items unchanged; not blocking.

No new defect from the fix (`is_kill_entry` takes `&mut self` only for `tabs.active()`; harmless).

VERDICT: accept

KANBAN-DONE F-24
