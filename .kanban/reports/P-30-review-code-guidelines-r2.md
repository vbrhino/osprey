# P-30 review — code-guidelines r2

Checked at HEAD 7e1dbcf, clean tree: fmt, clippy `-D warnings` clean; `cargo test -q ai_panel`: 21 passed.

r1 findings:
- Ctrl+Enter ungated — fixed: `pressed.ask = usable.ask && (asked || asked_by_key)`; test `ctrl_enter_starts_no_second_request` added.
- `show_answer` `return action` — fixed: `return None`.
- Garbled test name — fixed (no `usables` name remains).
- Per-frame `sql_blocks` allocation, Presses/Usable repetition — note/taste; Presses/Usable merged into `Buttons` with `click_button` helper. No new defect.

No new defects in the delta.

Note: during review the worktree briefly held an uncommitted edit in `select_provider` (`.and_then(|_id| None)`, failing `a_failure_is_shown_in_red_until_the_next_request`); it was gone on re-check. Not in HEAD.

VERDICT: accept

KANBAN-DONE P-30
