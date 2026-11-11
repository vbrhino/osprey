# A-04 review — test-coverage (r1)

`cargo test -q` passes. Both acceptance criteria have a test that fails against the old link-based rule (the link is closed in test 1; in test 2 the open link says "not local-only").

Findings:

- src/ui/app/tests/ai.rs:~205 (`a_tab_whose_profile_was_deleted_counts_as_local_only`) — empties `app.profiles` by hand, with the link still open. The real path is `app.delete(STORED_PROFILE)` (connection.rs:408), which also closes the link and reloads profiles; the test never runs it. A regression in how delete leaves the tab (for example it clears `tab.profile_id`, or reloads profiles in a way that changes the lookup) goes unseen. Low severity; use `app.delete` or add one assertion through it.
- src/ui/app/ai.rs:~111 — no test for a tab with `profile_id == None` (unsaved or new tab). It is the other fail-closed branch of `.and_then(..).is_none_or(..)`. A change to `is_some_and` or `unwrap_or(false)` would pass every current test. Low severity.
- src/ui/app/tests/ai.rs — no test that a closed connection of a profile *without* `ai_local_only` still lists and accepts cloud providers. A buggy "closed link ⇒ local-only" would pass all new tests (the card's "refuses nothing else" case only covers a connected link). Low severity.

VERDICT: accept

KANBAN-DONE A-04
