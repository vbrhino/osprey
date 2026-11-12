# A-17 review — architecture, round 3

Round-2 defect (statement count understates, `;`-only splitting): resolved by dropping the statement count (option offered in r2). `statements_in` and the lex imports are gone; the dialog shows "lines: N, batches: M". Reason is recorded in the doc comment of `counts` and in the card log. Tests updated to match. No second splitter, no new abstraction, no new defect. Only `src/ui/run_gate.rs` and the card log changed; public signatures unchanged; fmt/clippy/tests clean.

Note (not a defect): the card scope text still names "statement counts"; the overseer should accept the documented deviation or amend the card.

VERDICT: accept
KANBAN-DONE A-17
