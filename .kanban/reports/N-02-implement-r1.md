# N-02 — implement report (round 1)

Branch `kanban/N-02`, commit `dd9c479 N-02: Ctrl+Enter, a Run button, set_text`.

## Changed files

- `src/ui/editor.rs` (only file touched, per the brief's boundary)
  - `Editor::show`: shortcut is now `KeyboardShortcut::new(Modifiers::CTRL, Key::Enter)`, consumed
    before the `TextEdit` as before; a `ui.horizontal` with only the `Run` button above the
    `TextEdit`; `.hint_text(HINT)` on the `TextEdit`; trigger is `pressed || clicked`.
  - `Editor::set_text(text)`: `self.text = text; self.selection = None;`.
  - `const HINT: &str = "SQL — Ctrl+Enter or Run";` (private).
  - `sql_to_run` and `run_request` unchanged; only `run_request`'s doc line updated (Cmd → Run button).
  - Tests: 4 new (`ctrl_enter_runs_and_cmd_enter_does_not`, `the_run_button_runs_like_the_shortcut`,
    `a_blank_buffer_runs_nothing`, `set_text_clears_the_remembered_selection`,
    `an_empty_editor_shows_the_hint` — 5 counting the hint one) driven by a real
    `egui::Context::run_ui` frame with `RawInput` events; existing 8 tests untouched.

## Ctrl vs Cmd on macOS — checked in the egui source

`egui-0.37.0/src/data/input/modifiers.rs`: `Modifiers::CTRL` is `ctrl: true` only ("Either of the
control keys are down"), while the Mac ⌘ key sets `mac_cmd`/`command` and leaves `ctrl` false
(`Modifiers::MAC_CMD`, `Modifiers::COMMAND`). `consume_shortcut` → `consume_key` →
`matches_logically` → `cmd_ctrl_matches`: with `pattern.ctrl == true` and `self.ctrl == false` it
returns false, so Cmd+Enter does not match a CTRL pattern. The test feeds
`MAC_CMD | COMMAND` (what a Mac backend sends for ⌘) and asserts `None`.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All green: clippy `Finished ... dev profile` with no warnings; `93 passed; 0 failed; 2 ignored`
(lib), `2 passed` (bench_ingest example tests), `6 ignored` (live tests, need MSSQL_TEST_HOST).

Mutation check — each new test fails when the behaviour it guards is removed:
drop `.hint_text(HINT)` → hint test fails; `clicked = false` (no Run button) → button test fails;
drop `self.selection = None` in `set_text` → set_text test fails; back to `Modifiers::COMMAND` →
ctrl/cmd test fails.

## Left open

- `set_text` is not called anywhere yet — the panes that load SQL (history re-run N-18, explorer
  N-16) are other cards.
- The `set_text` test asserts on the private `selection` field: egui's own `TextEdit` keeps its
  cursor state per widget id, so a frame after `set_text` can report a fresh selection from egui
  itself; the widget-level path cannot isolate "our remembered selection" from that.
- `Editor::show` still returns the run request from the selection the widget reports in the same
  frame (M-10 semantics, unchanged).

KANBAN-DONE N-02
