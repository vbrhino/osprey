# N-20 review — test-coverage, round 2

Scope: round 1 findings against `24c443b`. Checked with `cargo fmt --check`, `clippy -D warnings` and `cargo test` (247 passed). Round 1's mutants were re-applied to a scratch copy, and the full suite was run on each one.

| R1 finding | Mutant | Result |
|---|---|---|
| Explorer `Send` → worker | `Send(_) => {}` | killed (`a_tree_command_goes_to_the_worker`) |
| Explorer `InsertSql` → editor | `InsertSql(_) => {}` | killed (`a_tree_select_lands_in_the_editor`) |
| reset on Connected | drop `reset()` in Connected | killed (`a_second_connection_starts_the_tree_over_without_a_disconnect`) |
| reset on Disconnected | drop `reset()` in Disconnected | survives: equivalent, see below |
| AC1 trivia asserts | — | removed from `an_explored_answer_fills_the_tree_and_is_not_asked_again` |
| history limit 500 | `HISTORY_LIMIT = 5` | killed (`the_log_lists_the_last_five_hundred_queries`) |
| `use_error` cleared on Connected / Disconnected | drop each clear | both killed |
| `history is not shown`, `favorites are not shown`, `the query is not starred` | drop each message | all killed |
| `favorites_error` / `history_error` cleared on a successful reload | drop each clear | both killed |
| `toggle_favorite` guard when there is no context | `panic!()` in the guard | killed (`a_star_without_a_context_writes_nothing`) |

Why the Disconnected reset counts as equivalent: the tree is not drawn while disconnected, and the next `Connected` resets it again (and that reset is now pinned). Whether the Disconnected reset runs therefore changes only the private `Explorer` state, never what the user sees or what is sent. A test that pinned it would be testing a private helper. The round 1 fix I suggested ("a late `Explored` after Disconnected is not taken") cannot fail through anything a user can observe. The new `a_late_answer_after_a_disconnect_is_not_taken_into_the_tree` exercises the Connected reset, which is still a valid scenario.

No new defects in the fix.

VERDICT: accept
KANBAN-DONE N-20
