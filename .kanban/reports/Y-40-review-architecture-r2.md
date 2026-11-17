# Y-40 review — architecture (r2)

Only commit since r1: dd5981e (view.rs, value_pane tests: pane reads the row in grid order). `grid.rs` and `value_view.rs` are unchanged since r1.

- src/ui/grid.rs:162-170, 497-510 — NOT fixed. `shown_text` still runs `compact_json` (parse + re-serialise of multi-line cells) and `moment_text` (parse + date allocation) on every visible cell every frame; canonical fast path still gone. Breaks "formatting never per frame" and the performance rules.
- src/ui/value_view.rs:131-139 — NOT fixed. `cached` still keeps every selected cell's value, never evicted.
- src/ui/value_view.rs:236-251 — NOT fixed. Objects still uncapped in `show_json`.
- dd5981e itself: no new defect seen.

VERDICT: rework
KANBAN-DONE Y-40
