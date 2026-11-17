# Y-40 review — code-guidelines r2

Only commit since r1: dd5981e (value pane row order; `view.rs`, tests). No r1 finding was touched.

## Not fixed
- src/ui/grid.rs:497-510 — `show_grid` cell arm still runs `shown_text` (→ `compact_json`) and `moment_text` every frame per visible cell; `is_canonical` shortcut not restored, no cache.
- src/ui/grid.rs:656-660 — `draw_cell_text` still builds `shown.to_owned()` / `format!` for `on_hover_text` every frame per cell.
- src/ui/grid.rs:497-499 — stale comment ("no cell is rebuilt and no `Cow` …") unchanged.
- src/ui/value_view.rs:163 — `Entry::holds` still compares up to 1 MiB per frame.
- src/ui/value_view.rs — objects' fields still uncapped (only `MAX_ARRAY_ITEMS`).
- src/ui/value_view.rs:78-79 — `let mut json/moment` if-let chain unchanged.

VERDICT: rework
KANBAN-DONE Y-40
