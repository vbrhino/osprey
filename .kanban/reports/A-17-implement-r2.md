# A-17 implement r2

## Changed (`src/ui/run_gate.rs`)
- Counts line is now `lines: N, batches: M, statements: S`; `plural` helper removed.
- Statement count added: `;`-separated non-empty token runs per batch, via `sql::lex` (no new public API). An unlexable batch adds 0.
- Counts computed once in `ConfirmDialog::new` (private `counts` field), not per frame.
- Doc comment states batches = those that run (`GO 3` = 3).
- Test `counts_are_of_what_runs` (GO 3, `;`, trailing `;`, Override kind); existing test updated to the new label.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green.

## Open
- Statements are `;`-separated only (matches the gate's own notion); `SELECT 1\nSELECT 2` counts as one. Redis/ES scripts count by the SQL lexer (approximate).

KANBAN-DONE A-17
