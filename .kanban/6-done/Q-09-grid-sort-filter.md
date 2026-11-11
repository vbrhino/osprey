---
id: Q-09
title: Grid: sortable headers, filter menus, display order
type: build
complexity: standard
depends_on: [Q-03, Q-07]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want to click a column header to sort and right-click to filter, so that I work with results the way other DB tools allow.

## Scope

- `src/ui/grid.rs`: `GridView`, `GridAction`, new `show_grid` signature
- `src/model/export.rs`: `order` parameter
- elsewhere only the compile fix the signature change forces (callers, struct literals, test helpers)

## Out of scope

- what the app does with an action (Q-24, Q-25)

## Acceptance criteria

- [x] the grid draws row `i` of the screen from source row `order[i]` when `order` is Some; row numbers show the display position
- [x] the sorted column's header shows SORT_ASCENDING / SORT_DESCENDING; a click on a header returns `GridAction::Sort(col)`
- [x] with `filterable`, the header context menu offers `Filter on column` → `FilterColumn(col)`, the cell menu `Filter on this value` / `Exclude this value` → `FilterValue { col, row: <source row>, exclude }`; without it those entries are absent
- [x] Ctrl+C on a cell or row copies the source row under the display row (tested with an order that is not the identity)
- [x] `export(rs, rows, order, …)`: `rows` counts display rows; with an order the output follows it (tested for CSV)
- [x] existing grid and export tests pass with `order: None` (same bugs caught)

## Artifacts

- brief (= plan): `.kanban/briefs/Q-09.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/Q-09-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's third feedback round (table click opens rows, sort, filter, nicer UI with pills, IntelliJ-style connections tree, Redis as a datasource).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 23:31 kanban-flow: implement on local
- 2026-11-11 00:05 kanban-flow: facets accept after 1 round(s) on local; merged; functional review: overseer
- 2026-11-11 03:42 overseer: functional accept — display order through draw, copy, export; sort/filter actions; filterable gate → 6-done
