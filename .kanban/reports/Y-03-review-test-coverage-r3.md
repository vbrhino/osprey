# Y-03 review r3 — test-coverage

`cargo test --lib tests::connection` → 41 passed. Mutation runs on a scratch copy of HEAD cbc48f4.

| Mutation | Result |
|---|---|
| `request_focus()` every frame restored (root cause) | all 41 pass — not caught |
| `hold_keys_for_modal` always passes keys through (guard off) | only the Ctrl+Enter editor test and the helper test fail; the new tree-row test still passes — not caught |

## r1 findings

- **Enter test still does not catch the root cause** — src/ui/app/tests/connection.rs `enter_in_the_password_prompt_connects_with_the_typed_password`: only the comment changed, and it now states the test guards the focus-request bug. It passes with the bug restored, so the claim is false. Make it fail on the old code (e.g. drive the frames so a focus request lands before the lost-focus read), or drop the claim.
- **Tree-row Enter test catches nothing** — `enter_in_the_password_prompt_does_not_click_the_focused_tree_row_behind_it`: passes with the key guard disabled. Also `workers.last()` pops the queue, so `workers.last().is_none()` after `connected_with` can never see a second connect through the same worker queue only if the second connect were queued before the first pop — it is queued after, so it would be missed? No: a second connect would push a new entry that `last()` returns as Some, but the test passes with the guard off, so the focused row "other" is evidently never clicked by Enter in kittest (focus() does not give egui key focus to the row). Criterion 3 (tree half) remains untested. Fix: make the row truly focused so the test fails with the guard off (verify by disabling `hold_keys_for_modal`).
- cancel/esc split and the hold/release helper test: fixed.

VERDICT: rework

KANBAN-DONE Y-03
