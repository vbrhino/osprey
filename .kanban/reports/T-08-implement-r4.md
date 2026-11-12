# T-08 implement r4 — merge of build

Commit: ad7b2d1 (merge of `build` into `kanban/T-08`).

## Conflicts and how they were resolved
- `examples/perf_frames.rs`: both sides added scenarios; `SCENARIOS` holds all 8.
- `src/ui/grid.rs`: build (U-02) stretches undragged columns to fill the window, using egui's
  resizable table, `table.reset()` and per-frame `laid_out` widths to notice a drag. T-08 replaced that
  table with exact columns, visible-columns-only layout and its own resize handle. Both behaviours are kept:
  - `GridFit` is now `{ base, dragged }`. The handle reports a drag directly, so `given`, `laid_out` and
    `DRAG_TOLERANCE` are gone.
  - Until a drag, the columns are drawn at `stretched(widths, room)`. After a drag, `widths` is drawn
    as it is.
  - The first drag copies the on-screen (stretched) widths into `widths`, applies the delta with the
    minimum clamp, and sets `base` to the new widths. Another result set (other widths) resets the fit.
  - `resize_handle` returns the drag delta, and `show_grid` applies it. The `show_grid` doc says so.
  - Column lefts, visible range, spacers and the arrow-key scroll target all use the widths drawn on screen.
  - Build's header `is_rect_visible` check was dropped, because off-screen columns are no longer laid out.
- Build's new link tests now pass `&mut widths` (the `frame_of` signature from T-08).
- `a_drag_narrower_than_the_minimum_stops_at_the_minimum` drags by -1000 instead of -200: the 3 columns
  are stretched to fill the test window first.
- `src/ui/app/view.rs` merged without conflicts.

## Verification
- `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (lib 1304 passed,
  5 ignored; rest green). This includes build's layout tests: dragged column not stretched, new result
  refits, grid fills the grown window.
- Perf (`cargo run --release --example perf_frames`), p95 with an 8 ms budget: `grid_wide_scroll` 2.4 ms,
  `grid_wide_hscroll` 2.2 ms.
- UAT (`--test uat -- --ignored --test-threads=1`, local test servers): 13 passed.

## Open
- Carried from r3: `.kanban/architecture.md` still lists `widths: &[f32]` for `show_grid`; the overseer
  needs to update it to `&mut [f32]`.
- Carried from r3: a drag while the slot's widths do not match the set lands in the per-frame `flat`
  fallback in `view.rs` and is lost (transient).

KANBAN-DONE T-08
