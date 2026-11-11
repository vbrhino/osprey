---
id: Z-14
title: Grid with its own column state (wide tables under 8 ms)
type: backlog
complexity: hard
depends_on: []
---

## Story

As a user of tables with hundreds of columns, I want horizontal scrolling under 8 ms per frame, so that wide tables scroll as smoothly as narrow ones.

## Scope

- `ui/grid.rs`: lay out only the visible columns (leading spacer + visible + trailing spacer), keeping column widths and user resizing in the grid's own state instead of `egui_extras::TableState` (which drops widths when the column count changes)

## Out of scope

- anything the story does not name

## Acceptance criteria

- [ ] `grid_wide_scroll` p95 ≤ 8 ms (now ~10–15 ms after R-23)
- [ ] a column the user resized keeps its width while scrolling horizontally (tested)

## Log

- 2026-11-11 `1-requirement` — remainder of R-23 (egui_extras costs per cell for every column).
