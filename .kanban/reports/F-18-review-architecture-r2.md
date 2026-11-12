# F-18 review — architecture facet (r2)

fmt, clippy `-D warnings`, tests green. Only the three files changed; no new defect from the rework.

## r1 findings
1. Whole buffer lexed and laid out per text change — **not fixed.** Implementer notes (implement-r2 "Open") that `TextEdit` needs the full galley and typing in a 50 000-line script is "not measured or budgeted". Neither fallback of r1 was done: no windowed lexing, no `editor_type_50k` scenario in `examples/perf_frames.rs`. architecture.md:1281 ("visible lines only") stays unverified for edits. Fix (cheap): add an `editor_type_50k` scenario, or show the per-edit cost in budget and document the deviation.
2. Second lexer — fixed: `sql_spans` doc now says why `sql::lex::tokenize` cannot serve (drops comments, fails on unterminated input).
3. Bracket scan — fixed: `BRACKET_REACH` 20 000, `is_bracket` pre-check, `same/other` byte test before `counts`.
4. Magic width — fixed: `WRAPPED_BRACKET_WIDTH`, `WASH_RADIUS`. (`chars().count()` per wash stays; minor, no action.)

VERDICT: rework

KANBAN-DONE F-18
