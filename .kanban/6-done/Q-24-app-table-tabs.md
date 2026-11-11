---
id: Q-24
title: App: table tabs with filters and server-side sort
type: build
complexity: hard
depends_on: [Q-06, Q-09, Q-10, Q-11, Q-12]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want a clicked table to open in its own tab where header clicks sort and filters narrow the rows on the server, so that I browse big tables correctly.

## Scope

- `src/ui/app/*.rs`: `OpenTable`, filter bar above the grid of table tabs, grid actions on table tabs

## Out of scope

- local sort of free query tabs (Q-25)
- profiles per tab (Q-15)

## Acceptance criteria

- [x] `OpenTable` → `tabs.open_table(TableQuery::new(..))` and runs it through the normal run gate (tested: one `Execute` with the generated SQL)
- [x] a table tab shows the filter bar; `Apply` regenerates the SQL into the editor and runs; a filter that `predicate()` refuses shows its message and sends nothing (tested)
- [x] `FilterColumn(col)` adds `Filter::new(column, type_name)` and focuses its value box, sends nothing; `FilterValue` adds `Filter::on_value(..)` from the source cell and runs at once (tested)
- [x] `Sort(col)` on a table tab calls `cycle_order` and re-runs (tested: the `Execute` SQL ends in `ORDER BY [c];` then `ORDER BY [c] DESC;`)
- [x] the grid of a table tab is `filterable` and shows the sorted column from `TableQuery.order`

## Artifacts

- brief (= plan): `.kanban/briefs/Q-24.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/Q-24-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's third feedback round (table click opens rows, sort, filter, nicer UI with pills, IntelliJ-style connections tree, Redis as a datasource).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 01:33 kanban-flow: implement on local
- 2026-11-11 01:57 kanban-flow: facets accept after 1 round(s) on local; merged; functional review: overseer
- 2026-11-11 03:42 overseer: functional accept — open/filter/sort through run gate; refused filter sends nothing → 6-done
