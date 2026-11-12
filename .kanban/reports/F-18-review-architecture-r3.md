# F-18 review — architecture facet (r3)

fmt, clippy `-D warnings` green; perf_frames tests 16/16. Delta since r2: `examples/perf_frames.rs` only; no new defect.

## r1/r2 findings
1. Whole buffer lexed and laid out per edit — fixed per the agreed fallback: scenario `editor_type_50k` added (clicks in, types one char per frame, fails unless every char landed), card-table and scenario tests added, deviation documented in the scenario doc and in implement-r3 (a `TextEdit` needs one galley of the whole buffer; measured ~66 ms/keystroke, over the 16 ms budget; lex ~31 ms, egui layout ~58 ms). The suite reports and never gates, and the card's criterion is scroll (0.2 ms, met). Windowed editing needs its own widget: follow-up card, not this one.
2. Second lexer — fixed (r2).
3. Bracket scan — fixed (r2).
4. Magic width — fixed (r2).

Follow-up (not blocking): open a card for a windowed editor so typing in a 50 000-line script fits 16 ms.

VERDICT: accept

KANBAN-DONE F-18
