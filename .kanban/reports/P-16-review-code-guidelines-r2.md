# P-16 review — code-guidelines, round 2

fmt, clippy `-D warnings`, tests: clean.

Round-1 findings:
- `probe_range` debug test — fixed (gone).
- `mem::take` of `self.text` — fixed (`TextEdit::multiline(&mut self.text)`, editor.rs:154).
- `candidates.get(selected).cloned()` — fixed (borrowed, editor.rs:171, :191).
- `request_sql(true, ..)` flag — fixed (`request` fn, no bool-literal flag).
- implicit early-return priority — fixed (`request` documents order: explain, run, definition).

New defect from the fix:
- src/ui/editor.rs:236 (`request`) — `sql_to_run(text, selection).to_owned()` runs every frame, even when no key/button fired; copies the whole editor buffer per frame (plus `self.selection.clone()` at the call site). Hot-path allocation the guideline forbids. Compute `sql` only inside the branches that need it (explain / run), or return early when nothing was triggered.

VERDICT: rework

KANBAN-DONE P-16
