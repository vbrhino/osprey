# Y-03 review r1 — test-coverage

Method: mutation runs on a scratch copy (project files untouched).

| Mutation | Caught? |
|---|---|
| `hold_keys_for_modal` disabled | yes (`keys_in_the_password_prompt_do_not_run_the_editor_behind_it`) |
| `ConnectFailed` no longer drops the session password | yes (`a_login_failure_after_the_prompt_…`) |
| Esc no longer closes the prompt | yes |
| `request_focus()` every frame restored (the root cause of the lost Enter) | **no** — all connection tests pass |

## Findings

- src/ui/app/tests/connection.rs:1014 (`enter_in_the_password_prompt_connects_with_the_typed_password`) — passes with the original bug restored (unconditional `field.request_focus()` in `password_prompt.rs`). The comment claims it guards the WSL lost-Enter regression, but kittest's synthetic Enter still yields lost_focus, so it catches nothing about the root cause. Acceptance criterion 1 is met; the regression guard is not. Fix: make the test fail on the old code (e.g. press Enter in the same frame as a focus request, or step frames so focus is re-requested between key and lost-focus read), or drop the WSL claim from the comment.
- src/ui/app/tests/connection.rs:1090 (`keys_in_the_password_prompt_do_not_run_the_editor_behind_it`) — criterion 3 says Enter must not trigger the tree *or* editor action. Only Ctrl+Enter vs. the editor is tested; plain Enter with a tree row selected/focused (tree action) is not. A bug that holds only some keys, or an Enter-triggered tree connect, goes unnoticed. Add a variant with a focused tree row and plain Enter, asserting no extra `Command::Connect`.
- src/ui/app/tests/connection.rs:1060 (`cancel_and_esc_…`) — two scenarios in one test; the first assert failure hides the second. Also the Cancel case never asserts `session_passwords` is empty (only the Esc case does). Split, assert in both.
- src/ui/app/panels.rs:25-43 (`hold_keys_for_modal`/`release_keys`) — no test that with no modal open the keys pass through untouched, and that they are returned to the prompt (only indirectly via Enter test). A bug that always swallows keys, or fails to release them with a modal on top of a non-prompt dialog, is only caught if existing shortcut tests happen to cover it. Add a small pure-ish test on the pair.
- src/ui/app/tests/connection.rs:1128 (`a_login_failure_…`) — fine for criterion 4 but only exercises `ConnectFailed` via the Enter path; a failure reported on the Connect-button path shares code, so no gap. No action.

VERDICT: rework

KANBAN-DONE Y-03
