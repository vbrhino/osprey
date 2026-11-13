# Y-03 review r2 — test-coverage

Tests: `cargo test --lib tests::connection` → 40 passed.

## r1 findings

| r1 finding | Status |
|---|---|
| Enter test does not fail on the restored root-cause bug (unconditional `request_focus()`); WSL comment misleading | **Not fixed** — test and comment unchanged (src/ui/app/tests/connection.rs, `enter_in_the_password_prompt_connects_with_the_typed_password`). Either make it fail on the old code or drop the regression claim from the comment. |
| Criterion 3: plain Enter vs. tree action not tested | **Not fixed** — only `ctrl_enter_in_the_password_prompt_does_not_run_the_editor_behind_it` (editor). No test with a focused/selected tree row and Enter asserting no extra `Command::Connect`. |
| cancel/esc combined, Cancel lacked `session_passwords` assert | Fixed — split into two tests, both assert prompt closed, no session password, no connect. |
| No test for hold/release helpers | Fixed — `keys_are_held_only_while_a_modal_is_open_and_handed_back` covers pass-through and hold+return. |

No new defects from the fixes.

VERDICT: rework

KANBAN-DONE Y-03
