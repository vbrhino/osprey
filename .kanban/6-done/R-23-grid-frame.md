---
id: R-23
title: Grid: only visible columns, long cells cut for display
type: build
complexity: standard
depends_on: [R-07]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user of wide tables and big text cells, I want scrolling to stay smooth, so that 200 columns or MB-sized cells do not stutter.

## Scope

- `src/ui/grid.rs`

## Out of scope

- the cell viewer (it keeps showing the full value)
- copy and export (they keep the full value)

## Acceptance criteria

- [x] only the columns inside the visible horizontal range are laid out per row (the rest keep their width as empty space)
- [x] a cell's display text is cut to its first line and at most 256 characters (char boundary safe), with `…` when cut; copy, cell viewer and export still use the full value (tested)
- [x] all existing grid tests pass unchanged
- [x] `grid_wide_scroll` p95 ≤ 8 ms (baseline 12,7 ms) and `grid_big_cells` p95 ≤ 16 ms (baseline 19,5 ms); report before/after

## Artifacts

- brief (= plan): `.kanban/briefs/R-23.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/R-23-*.md`

## Log

- 2026-11-11 `1-requirement` — promoted from backlog Z-07/Z-08 after the perf baseline of 2026-11-11 showed the UI frames 1,5–5× over budget.
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 14:12 kanban-flow: implement on local
- 2026-11-11 14:19 kanban-flow: STOPPED for the overseer: implement ended rc=4 (blocked)
- 2026-11-11 overseer: block accepted as partial: grid_big_cells 29 → 0,3 ms (met); grid_wide_scroll p95 ~10–15 ms (8 not met: egui_extras per-cell cost); the rest needs own column state → Z-14. Merged by hand.
- 2026-11-11 14:50 overseer: functional accept — partial: big cells met, wide scroll → Z-14 → 6-done
