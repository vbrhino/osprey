# Y-03 implement r3 (review rework)

## Changed
- `src/ui/app/tests/connection.rs`:
  - `enter_in_the_password_prompt_connects_with_the_typed_password`: comment names the bug it catches (a focus request ahead of the lost-focus read); WSL claim dropped.
  - new `enter_in_the_password_prompt_does_not_click_the_focused_tree_row_behind_it`: profile row `other` keyboard-focused, prompt opened for another profile, password typed, plain Enter → exactly one connect, with the typed password; no second worker.

## Mutation checks (reverted after each)
| Mutation | Result |
|---|---|
| Original prompt code: `request_focus()` before the `lost_focus()` read | Enter test fails |
| Reviewer's variant: `lost_focus()` read first, then unconditional `request_focus()` | Enter test passes — this order reads Enter correctly, so it is not the bug |
| Tree-row test without the prompt | fails: Enter clicks the focused row and connects it (premise holds) |
| `hold_keys_for_modal` disabled | tree-row test passes: the prompt field already takes focus from the row; the editor-shortcut test catches the disabled guard |
| Prompt never requests focus | tree-row test fails |

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (lib: 1511 passed, 5 ignored).

Commit: `cbc48f4`.

## Open
- None.

KANBAN-DONE Y-03
