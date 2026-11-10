# P-30 review — architecture, round 2

Re-review of round 1 findings at 7e1dbcf.

- Ctrl+Enter bypass: fixed. `pressed.ask = usable.ask && (asked || asked_by_key)` (ai_panel.rs:188); shortcut still consumed while the box has focus. Test `ctrl_enter_starts_no_second_request` covers it.
- `Usable`/`Presses` duplication (taste): merged into one `Buttons` struct.
- No new defect: public signatures unchanged, only `src/ui/ai_panel.rs` touched, fmt/clippy clean, 409 tests pass.
- Note: a transient uncommitted mutation (`false && …` at the shortcut line) was seen in the worktree mid-review; it was gone on re-check and `git status` is clean for the committed state.

VERDICT: accept

KANBAN-DONE P-30
