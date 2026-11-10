# P-20 — implement report (r1)

## Changed

- `src/ui/plan_view.rs` (only file): `cost_share`, `show_plan` + private `show_node`,
  `operator_line`, `text_format`, `rows_are_off`, `rows`, `percent`; consts `ROWS_OFF_BY` (10×),
  `EXPENSIVE` (0.25), `WARNING` (⚠), `ROWS_OFF` (red). 9 tests in `mod tests`.

## How it meets the criteria

- `cost_share`: `own_cost / total`, `clamp(0.0, 1.0)`; `total <= 0` → 0.
- `show_plan`: statement's first line (monospace) with the full text on hover, then a
  `CollapsingHeader` per operator with `default_open(true)`. Each node line: `physical_op`,
  `logical_op` in weak colour only when it differs, object in monospace, `est N rows`,
  `actual N rows` (red when `actual > 10×est` or `actual < est/10`), warnings as `⚠ Name`.
  Node body: `ProgressBar` with the share as `%`. Share ≥ 25% → strong colour.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy `Finished` with no warnings; `490 passed; 0 failed; 4 ignored` (lib), plus
doc-tests/integration runs all ok. Committed as `1ac3aaa P-20: plan view with operator tree and cost bars`.

## Notes / open

- egui 0.37 has no bold font: `RichText::strong()` is only a stronger colour, so "≥ 25% in bold"
  is drawn as `visuals.strong_text_color()` (test `an_expensive_node_is_drawn_strong` asserts that).
  If real bold is wanted, a bold font must be registered in the app's `FontDefinitions` — out of scope here.
- The cost bar is drawn in the node's body, so a node the user collapses hides its own bar; every
  branch opens by default, so the whole tree shows its bars on first view.
- Nothing wires `show_plan` into `ui/app.rs` yet — that is P-21 per architecture.md.
- Tests drive egui headlessly (`ctx.run_ui`, read `output.shapes`); the hover test sets
  `interaction.tooltip_delay = 0` on its own context, since egui otherwise waits 0.5 s of pointer
  rest before a tooltip is drawn.

KANBAN-DONE P-20
