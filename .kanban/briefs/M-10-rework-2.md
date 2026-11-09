# M-10 — SQL editor with run-selection shortcut

You implement card M-10 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/M-10-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Implement `sql_to_run` and `Editor` in `src/ui/editor.rs` exactly as in `.kanban/architecture.md`.
Acceptance criteria in the card; `sql_to_run` needs tests, `show` is exempt.

## Constraints
- `sql_to_run`: convert char indices to byte offsets via `char_indices()` (end-of-text = `text.len()`), then slice and `trim()`.
- `Editor` private field `selection: Option<std::ops::Range<usize>>` updated from the `TextEdit` output's cursor range
  (`output.cursor_range` → primary/secondary char index) every frame.
- In `show`: first `ui.input_mut(|i| i.consume_shortcut(&egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, egui::Key::Enter)))`,
  then `egui::TextEdit::multiline(&mut self.text).code_editor().desired_width(f32::INFINITY).desired_rows(12).show(ui)`.
- `impl Default for Editor` delegating to `new` (clippy `new_without_default`).

## Pointers
- `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/egui-0.37.0/src/widgets/text_edit/` — `TextEdit::show`, `TextEditOutput`, `CCursorRange`.

## Boundaries
Only `src/ui/editor.rs`.

## Acceptance criteria
- [ ] no selection or an empty selection → the whole text, trimmed
- [ ] a selection → that text, trimmed; ranges are char indices, so a selection after multi-byte chars (`é`, `€`) returns the right slice
- [ ] a reversed range (start > end) is treated as the same selection
- [ ] a range past the end is clamped to the text
- [ ] Cmd/Ctrl+Enter makes `show` return `Some(sql)` and does not insert a newline; whitespace-only SQL returns `None` (checked by the overseer)

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).


## Rework round 2: fix these review findings (your code is on this branch)

### architecture
# M-10 review — architecture (r1)

Scope check: `git diff build...HEAD` touches only `src/ui/editor.rs`. Public signatures match `architecture.md` (`sql_to_run`, `Editor { pub text, private selection }`, `new`, `show`). No new dependency, trait or generic. `impl Default` is the clippy `new_without_default` companion, not an extra abstraction. `cargo fmt --check`, `clippy -D warnings`, `cargo test` pass (46 passed, 1 ignored).

## Findings

- `src/ui/editor.rs:44-49,60-61` — the `bool` from `consume_shortcut` is thrown away; `show` returns `Some(sql)` on **every frame** the buffer is non-blank, not only on Cmd/Ctrl+Enter. — Breaks the fixed contract `show(..) -> Option<String> // Some(sql) on Ctrl/Cmd+Enter`. M-13's `App` will treat each `Some` as a run request: one `Command::Execute` per repaint, a fresh `query_id` per frame (Session drops every earlier query's events), and the DB thread flooded with queries while the user types. Fix: `let run = ui.input_mut(|i| i.consume_shortcut(..));` and return `None` unless `run`. No test catches it, because `show` has none; the overseer's functional check must cover this criterion.




### code-guidelines
# M-10 review — code-guidelines, round 1

Scope: `git diff build...HEAD` (only `src/ui/editor.rs`). `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test -q`: all green (46 passed, 1 ignored).

## Findings

- `src/ui/editor.rs:44-49` and `:60-61` — the `bool` from `consume_shortcut` is thrown away; `show` then returns `Some(sql)` on every frame whenever the buffer is non-blank, pressed or not. — Defect: a caller running the returned SQL would execute it every repaint. AC 5 (“Cmd/Ctrl+Enter makes `show` return `Some(sql)`”) is not met. Fix: `let run = ui.input_mut(|i| i.consume_shortcut(..));` and gate the result on it: `run.then(|| sql_to_run(..)).filter(|s| !s.is_empty()).map(str::to_owned)`. Keep the consume ahead of `TextEdit::show`, so the Enter never reaches the widget as a newline.
- `src/ui/editor.rs:60-61` — follows from the defect above: `sql_to_run(..)` plus `to_owned()` run on every frame, so a `String` is allocated per repaint. — This is the hot path the brief names. Once the shortcut gates the result, the allocation happens only on Cmd/Ctrl+Enter.
- `src/ui/editor.rs:6`, `:28` — `std::ops::Range` is written out in full twice. — Small: a `use std::ops::Range;` reads more cleanly. Not blocking.
- No test covers `show` returning `None` without the shortcut, which is why the defect got past green tests. — Pulling the decision into a pure helper, e.g. `fn requested_sql(pressed: bool, text, selection) -> Option<String>`, would make it unit-testable without egui.





### test-coverage
# M-10 review — test-coverage, round 1

Scope: `git diff build...HEAD` (`src/ui/editor.rs` only). `cargo test -q`: 46 passed, 0 failed.

## Findings

- `src/ui/editor.rs:44-49,60-61` — `consume_shortcut(...)` returns whether Cmd/Ctrl+Enter was pressed, but the bool is discarded. `show` therefore returns `Some(sql)` on **every frame** the buffer is non-blank, pressed or not. Criterion 5 is broken. No test catches it because the run decision (pressed? + blank → `None`) lives inline in `show`, which is exempt. Fix: capture the bool, and move the decision into a pure helper (e.g. `fn run_request(pressed: bool, text: &str, selection: Option<Range<usize>>) -> Option<String>`) with tests: not pressed → `None`; pressed + whitespace-only buffer → `None`; pressed + whitespace-only selection → `None`; pressed + text → `Some(trimmed)`. This is the seam whose absence let the bug through.
- `src/ui/editor.rs` tests — criterion 5's "whitespace-only SQL returns `None`" has no test at any level; `sql_to_run("   \n ", None) == ""` is the minimum (one assertion in `no_or_empty_selection_runs_the_whole_buffer`), the helper above covers the rest.
- `src/ui/editor.rs:107` `a_range_past_the_end_is_clamped` — no case with **both** ends past the end (e.g. `Some(20..30)` on `"SELECT 1"` → `""`). A clamp that only clamps `end` (`text[start_byte..]` with an unchecked start) would panic there and pass the current test. Add one assertion.

Covered adequately (each test catches a plausible bug): empty-selection fallback, selection-only slicing + trim, char-vs-byte offsets (byte slicing panics inside `€`), reversed range (unswapped slice panics), end clamping at and past the last multi-byte char.



