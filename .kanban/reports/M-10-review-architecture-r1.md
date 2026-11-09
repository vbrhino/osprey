# M-10 review — architecture (r1)

Scope check: `git diff build...HEAD` touches only `src/ui/editor.rs`. Public signatures match `architecture.md` (`sql_to_run`, `Editor { pub text, private selection }`, `new`, `show`). No new dependency, trait or generic. `impl Default` is the clippy `new_without_default` companion, not an extra abstraction. `cargo fmt --check`, `clippy -D warnings`, `cargo test` pass (46 passed, 1 ignored).

## Findings

- `src/ui/editor.rs:44-49,60-61` — the `bool` from `consume_shortcut` is thrown away; `show` returns `Some(sql)` on **every frame** the buffer is non-blank, not only on Cmd/Ctrl+Enter. — Breaks the fixed contract `show(..) -> Option<String> // Some(sql) on Ctrl/Cmd+Enter`. M-13's `App` will treat each `Some` as a run request: one `Command::Execute` per repaint, a fresh `query_id` per frame (Session drops every earlier query's events), and the DB thread flooded with queries while the user types. Fix: `let run = ui.input_mut(|i| i.consume_shortcut(..));` and return `None` unless `run`. No test catches it, because `show` has none; the overseer's functional check must cover this criterion.

VERDICT: rework
KANBAN-DONE M-10
