# N-02 — implement report (round 2)

Branch `kanban/N-02`, commit `5ca5939 N-02: keep the selection through Run, drop the loaded cursor, tests through show()`.
Only `src/ui/editor.rs` touched.

## Findings fixed

**test-coverage 1 — `set_text` did not clear the cursor that runs.** Confirmed the probe: focused editor,
0..8 selected, `set_text("SELECT 1234567890")`, Ctrl+Enter → `Some("SELECT 1")`.
Fix: the `TextEdit` now has a stable id (`ui.make_persistent_id(TEXT_ID)`), and `set_text` sets
`stale_cursor`, which makes the next `show` drop that id's `egui::text_edit::TextEditState` before the
widget is shown. The test drives `show()`: click to focus → Ctrl+A → `set_text` → Ctrl+Enter → whole new text.

**test-coverage 2 — no test sent a selection through `show()`.** New test
`a_selection_runs_whichever_trigger_is_used`: focus, Shift+ArrowDown (selection 9..0 of
`"SELECT 1\nSELECT 2"`), then Ctrl+Enter and a Run click, both must give `Some("SELECT 1")`.
That probe found a second real bug the r1 code had: **clicking Run surrendered the editor's focus in
the same frame** (egui `context.rs:1844` — the TextEdit's own `interact` surrenders focus on a press
elsewhere), so `output.cursor_range` was `None` and Run sent the whole buffer instead of the selection.
Fix: `show` reads the selection from egui's `TextEditState` at the **start** of the frame instead of
from `TextEditOutput::cursor_range`, so the trigger sees the selection as it was when it fired.
`request_focus` on the button does not help — the TextEdit's `interact` releases it again in that frame.

**test-coverage 3 — hint asserted against the constant.** Now against the literal
`"SQL — Ctrl+Enter or Run"`.

**code-guidelines (minor, taken):** `drew` uses `matches!`; `a_blank_buffer_runs_nothing` keeps both
triggers with a comment saying the shortcut half is the Run wiring, the blank logic itself is
`a_press_on_blank_text_is_no_run_request`.

## Changed

- `src/ui/editor.rs`
  - `Editor` gains private `stale_cursor: bool`; `TEXT_ID` const for the persistent widget id.
  - `set_text`: `text`, `selection = None`, `stale_cursor = true`.
  - `show`: id + state drop + selection read at frame start; `.id(id)` on the `TextEdit`; Run button and
    Ctrl+Enter unchanged; `run_request(pressed || clicked, ..)`.
  - Tests: `set_text_clears_the_remembered_selection` (field-level) replaced by
    `set_text_loads_the_whole_buffer` (through `show`); `the_run_button_runs_like_the_shortcut`
    replaced by `a_selection_runs_whichever_trigger_is_used` (button + shortcut, with a selection);
    hint test literal; helpers `top_left`, `key`, `enter`, `click`, `show` (one `ctx.run_ui` frame).

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
Green: clippy no warnings; lib `93 passed; 0 failed; 2 ignored`; example tests `2 passed`; live tests `6 ignored`.

Mutation probes (each reverted after): drop the `TextEditState` removal → `set_text_loads_the_whole_buffer`
fails; read the selection from `TextEditOutput::cursor_range` again → the Run assert of
`a_selection_runs_whichever_trigger_is_used` fails (line 284, whole buffer instead of the selection);
`Modifiers::COMMAND` → ctrl/cmd test fails; drop `.hint_text` → hint test fails; `sql_to_run(text, None)`
in the run → selection test fails; drop the blank filter → blank-buffer tests fail.

## Left open

- Clicking Run still takes keyboard focus from the editor (egui releases it on a press elsewhere);
  the run result is now focus-independent, so this is only about where the caret is afterwards.
- `set_text` is not called anywhere yet — the loading panes are N-16/N-18.
- The egui `TextEditState` for the editor is now keyed by a fixed id; if a second editor pane is ever
  shown in one `Ui`, it needs its own id salt.

KANBAN-DONE N-02
