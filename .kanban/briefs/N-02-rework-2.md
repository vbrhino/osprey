# N-02 — Editor: Ctrl+Enter, a Run button, set_text

You implement card N-02 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/N-02-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Change `src/ui/editor.rs` to the `Editor` of `.kanban/architecture.md`: Ctrl+Enter instead of Cmd+Enter,
a Run button, `set_text`.

## Constraints
- Shortcut: `egui::KeyboardShortcut::new(egui::Modifiers::CTRL, egui::Key::Enter)`, consumed before the
  `TextEdit` is shown (as now). Check in `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/egui-0.37.0/src/data/input/modifiers.rs` that `CTRL` is the
  Control key on macOS and that Cmd+Enter does not match it.
- Layout: `ui.horizontal` with the `Run` button (and nothing else) above the `TextEdit`; `.hint_text(..)` on the
  `TextEdit`.
- `set_text(text)`: `self.text = text; self.selection = None;`.
- Keep `sql_to_run` and `run_request` as they are; extend `run_request` only if both triggers need it
  (`pressed || clicked`).

## Pointers
- `src/ui/editor.rs` (current), its tests.

## Boundaries
Only `src/ui/editor.rs`.

## Acceptance criteria
- [ ] Ctrl+Enter (the physical Control key, also on macOS) returns `Some(sql_to_run(..))`; Cmd+Enter does not
- [ ] a `Run` button above the editor returns the same `Some(sql)` when clicked
- [ ] a blank buffer runs nothing (both ways)
- [ ] `set_text` replaces the buffer and clears the remembered selection, so the next run sends the whole new text
- [ ] an empty editor shows the hint `SQL — Ctrl+Enter or Run`

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.
- Never put a real hostname, user or password in code or tests: use `example.test`, `sa`, `secret`.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).
Never connect to a server on port 1433: on this machine it is a tunnel to a client's server.


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
# N-02 review — test-coverage (r1)

Checked: `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all green. Mutation probes ran in a scratch copy, not in the repo.

## Findings

- `src/ui/editor.rs:163` (`set_text_clears_the_remembered_selection`): the test feeds `editor.selection` straight into `sql_to_run` and never goes through `show()`. But `show()` overwrites `self.selection` from the TextEdit's `cursor_range` (`editor.rs:78-80`) before it calls `run_request`, so clearing the field has no effect on what actually runs. The cursor that matters is stored in egui's `TextEditState`, and `set_text` leaves it alone.
  - Probe: editor focused with 0..8 selected, then `set_text("SELECT 1234567890")`, then Ctrl+Enter. `show()` returned `Some("SELECT 1")` instead of the whole new text. The AC fails and every test still passes.
  - When it happens: any load while the editor has focus, i.e. a keyboard or programmatic load. A mouse click in another pane surrenders focus (`egui context.rs:1850`), which hides the bug. Panes that call `set_text` are coming in later cards.
  - Fix: make the test drive `show()`: focus, select, `set_text`, Ctrl+Enter, expect the whole text. That test fails today. Making it pass means `set_text` must also reset the widget's cursor, e.g. by keeping the TextEdit id and clearing its `TextEditState`. That fix is in `editor.rs`, so it is in scope.
- `src/ui/editor.rs:262` (`the_run_button_runs_like_the_shortcut`): it only clicks with no selection, so it can't tell `sql_to_run(text, selection)` apart from `self.text.trim()`. A Run button that ignores the selection would pass. Add the case "select 0..8 of a two-statement buffer, click Run, expect the selection only". My probe shows the current code passes it: the button is drawn before the TextEdit, so the selection is read before focus is surrendered. The same applies to Ctrl+Enter at `:243`: no test sends a selection through `show()`, only through `run_request` directly.
- `src/ui/editor.rs:289` (`an_empty_editor_shows_the_hint`): it asserts against the `HINT` constant, not the literal from the AC. A typo or a change of wording in `HINT` (for example back to "Cmd+Enter") still passes. Assert `"SQL — Ctrl+Enter or Run"` literally.



