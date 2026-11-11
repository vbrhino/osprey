# A-20 review — architecture (r1)

Checked: `git diff build...HEAD`, fmt/clippy/test all pass. `architecture.md` is not in the worktree; judged against the card scope.
Scope respected: no Cargo.toml/lib.rs/mod.rs change, no new traits/generics; the new API surface is `Tabs::close_active` (one line). Threading untouched.

Findings (all minor, none block):
- src/ui/editor.rs:150-152 — doc of `show` still says "Ctrl+L", "Ctrl+Shift+L", "Ctrl+Space" although L/Shift+L now use COMMAND and Alt+Space also completes; the same in the `Keys` field docs (editor.rs:85-91) — docs drift from behaviour.
- src/ui/app/export.rs:294 — `insert_table` needs exactly one batch; `SELECT … FROM x` followed by `GO 2` now yields two batches, so the INSERT export falls back to `EXPORT_TABLE`. Edge case, only note.
- src/sql/batch.rs:116 — `GO n` above `MAX_REPEAT` (1000) is left in the batch so the server's syntax error is the "message"; acceptable for "refused with a clear message", but the message is the server's, not the app's. Fine if the card owner accepts that.

No over-engineering, no gaps vs. acceptance criteria (Cmd+Enter and Cmd+W tests present; `GO 3` test present).

VERDICT: accept

KANBAN-DONE A-20
