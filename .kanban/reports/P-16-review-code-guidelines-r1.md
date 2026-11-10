# P-16 review — code-guidelines, round 1

fmt, clippy `-D warnings` and tests: clean.

Findings:
- src/ui/editor.rs (end of `mod tests`, `probe_range`) — leftover debug test: `println!` only, no assertion, tests nothing — dead code; delete it.
- src/ui/editor.rs `show`, `let mut text = std::mem::take(&mut self.text)` block — needless take/restore; `TextEdit::multiline(&mut self.text)` worked before and `output` does not borrow the buffer — a failing early path would also leave `self.text` empty; use `&mut self.text` directly.
- src/ui/editor.rs `show`, `candidates.get(selected).cloned()` — clones a `Candidate` (three `String`s) only to read `insert`; `candidates` is a separate Vec, so borrow (`.get(selected)`) and call `apply_candidate(&mut self.text, range, &candidate.insert)`.
- src/ui/editor.rs `show`, `request_sql(true, ..)` — bool literal as a flag argument; the explain branch could call `sql_to_run` + non-empty filter directly, or `request_sql` take the trigger as `Option`. Taste.
- src/ui/editor.rs `show`, early `return` on explain and F12 — a Run and an Explain (or F12) in the same frame drops the later one; harmless in practice, but `match`/priority order is implicit. Taste.

VERDICT: rework

KANBAN-DONE P-16
