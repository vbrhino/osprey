# N-02 review — test-coverage (r1)

Checked: `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all green. Mutation probes ran in a scratch copy, not in the repo.

## Findings

- `src/ui/editor.rs:163` (`set_text_clears_the_remembered_selection`): the test feeds `editor.selection` straight into `sql_to_run` and never goes through `show()`. But `show()` overwrites `self.selection` from the TextEdit's `cursor_range` (`editor.rs:78-80`) before it calls `run_request`, so clearing the field has no effect on what actually runs. The cursor that matters is stored in egui's `TextEditState`, and `set_text` leaves it alone.
  - Probe: editor focused with 0..8 selected, then `set_text("SELECT 1234567890")`, then Ctrl+Enter. `show()` returned `Some("SELECT 1")` instead of the whole new text. The AC fails and every test still passes.
  - When it happens: any load while the editor has focus, i.e. a keyboard or programmatic load. A mouse click in another pane surrenders focus (`egui context.rs:1850`), which hides the bug. Panes that call `set_text` are coming in later cards.
  - Fix: make the test drive `show()`: focus, select, `set_text`, Ctrl+Enter, expect the whole text. That test fails today. Making it pass means `set_text` must also reset the widget's cursor, e.g. by keeping the TextEdit id and clearing its `TextEditState`. That fix is in `editor.rs`, so it is in scope.
- `src/ui/editor.rs:262` (`the_run_button_runs_like_the_shortcut`): it only clicks with no selection, so it can't tell `sql_to_run(text, selection)` apart from `self.text.trim()`. A Run button that ignores the selection would pass. Add the case "select 0..8 of a two-statement buffer, click Run, expect the selection only". My probe shows the current code passes it: the button is drawn before the TextEdit, so the selection is read before focus is surrendered. The same applies to Ctrl+Enter at `:243`: no test sends a selection through `show()`, only through `run_request` directly.
- `src/ui/editor.rs:289` (`an_empty_editor_shows_the_hint`): it asserts against the `HINT` constant, not the literal from the AC. A typo or a change of wording in `HINT` (for example back to "Cmd+Enter") still passes. Assert `"SQL — Ctrl+Enter or Run"` literally.

VERDICT: rework
KANBAN-DONE N-02
