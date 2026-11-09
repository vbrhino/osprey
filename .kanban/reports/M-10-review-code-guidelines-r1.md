# M-10 review — code-guidelines, round 1

Scope: `git diff build...HEAD` (only `src/ui/editor.rs`). `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test -q`: all green (46 passed, 1 ignored).

## Findings

- `src/ui/editor.rs:44-49` and `:60-61` — the `bool` from `consume_shortcut` is thrown away; `show` then returns `Some(sql)` on every frame whenever the buffer is non-blank, pressed or not. — Defect: a caller running the returned SQL would execute it every repaint. AC 5 (“Cmd/Ctrl+Enter makes `show` return `Some(sql)`”) is not met. Fix: `let run = ui.input_mut(|i| i.consume_shortcut(..));` and gate the result on it: `run.then(|| sql_to_run(..)).filter(|s| !s.is_empty()).map(str::to_owned)`. Keep the consume ahead of `TextEdit::show`, so the Enter never reaches the widget as a newline.
- `src/ui/editor.rs:60-61` — follows from the defect above: `sql_to_run(..)` plus `to_owned()` run on every frame, so a `String` is allocated per repaint. — This is the hot path the brief names. Once the shortcut gates the result, the allocation happens only on Cmd/Ctrl+Enter.
- `src/ui/editor.rs:6`, `:28` — `std::ops::Range` is written out in full twice. — Small: a `use std::ops::Range;` reads more cleanly. Not blocking.
- No test covers `show` returning `None` without the shortcut, which is why the defect got past green tests. — Pulling the decision into a pure helper, e.g. `fn requested_sql(pressed: bool, text, selection) -> Option<String>`, would make it unit-testable without egui.

VERDICT: rework

KANBAN-DONE M-10
