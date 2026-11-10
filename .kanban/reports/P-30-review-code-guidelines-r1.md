# P-30 review — code-guidelines r1

fmt, clippy `-D warnings`: clean.

- src/ui/ai_panel.rs `show_controls` (`asked_by_key = focused && consume_shortcut`) — Ctrl+Enter is not gated by `usable.ask`; only the button click is. While a request runs (box keeps focus, `usable.ask == false`) Ctrl+Enter yields `presses.ask` → `AiAction::Request`, a second command while the panel follows the first id (the very scenario `running_leaves_only_cancel_usable` guards against; AC: only Cancel while running). Fix: `asked_by_key = usable.ask && focused && ...` (compute `usable` first), add a test with a running panel + Ctrl+Enter.
- src/ui/ai_panel.rs `show_answer` — `let mut action = None; ... return action;` returns a known `None`; write `return None` / init `action` after the early return.
- src/ui/ai_panel.rs `show_answer` — `sql_blocks(&self.answer)` re-parses and allocates a `Vec<String>` every frame while streaming, then `show_block` clones again on click. Acceptable for UI sizes; note only (no change required).
- src/ui/ai_panel.rs test `a_blank_question_or_a_missing_provider_usables_no_task` — name is garbled ("usables"); rename e.g. `a_blank_question_or_a_missing_provider_allows_no_task`.
- src/ui/ai_panel.rs `Presses` / `Usable` — six parallel bool fields each, the button row repeats the same `add_enabled(...).clicked()` six times; table-driven (array of (label, enabled)) would shrink it. Taste, not a defect.

VERDICT: rework

KANBAN-DONE P-30
