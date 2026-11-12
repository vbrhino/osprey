# A-17 review — architecture, round 2

Round-1 findings:
- Statement count missing — fixed in form (`statements_in`), but see new defect below.
- Counts per frame — fixed: computed once in `ConfirmDialog::new` (private field).
- `plural` helper — fixed: removed.
- `GO n` semantics undocumented — fixed: doc comment states "`GO 3` counts three".

Scope/threading: only `src/ui/run_gate.rs` changed; public signatures unchanged; `tokenize`/`TokenKind` are in the architecture.md lex API. fmt, clippy, tests clean.

New defect introduced by the fix:
- src/ui/run_gate.rs `statements_in` — statements are counted only as `;`-separated runs. architecture.md (SQL section) says T-SQL needs no `;` between statements, and `readonly.rs` handles that via statement-start detection. So a script `SELECT 1\nUPDATE a ...\nDELETE ...` with no `;` shows "statements: 1". The new test itself asserts `statements: 2` for a 41-line script of ~40 statements (the `dialog_shows_the_whole_script_and_its_counts` expectation encodes the undercount). The confirm dialog's count then understates what runs — the opposite of the card's purpose ("confirm what really runs"). Count by statement starts (same rule as the read-only classifier; reuse/expose it rather than a second splitter) or drop the statement count and say so on the card. Fix the test expectation accordingly.

VERDICT: rework
KANBAN-DONE A-17
