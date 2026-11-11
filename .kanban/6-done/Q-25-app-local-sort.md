---
id: Q-25
title: App: local sort of query results off the UI thread
type: build
complexity: standard
depends_on: [Q-24]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want to sort the rows of any query by clicking a header, without the window freezing on big results.

## Scope

- `src/ui/app/*.rs`: `Sort` on free query tabs, sort thread, display order for copy, cell viewer and export

## Out of scope

- table tabs (Q-24)

## Acceptance criteria

- [x] `Sort(col)` on a free query tab cycles asc → desc → off on that tab's `order`; the permutation comes from `model::sort::sort_order` on a short-lived thread with a clone of the set, delivered over a channel like exports (tested with a fake: the result lands on the tab that asked, a stale result for another set or tab is dropped)
- [x] while the tab's query runs, `Sort` is ignored
- [x] the grid, the cell viewer, row copy and export of that set use the permutation (tested for the cell viewer and export)
- [x] running the tab again clears its order

## Artifacts

- brief (= plan): `.kanban/briefs/Q-25.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/Q-25-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's third feedback round (table click opens rows, sort, filter, nicer UI with pills, IntelliJ-style connections tree, Redis as a datasource).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 02:04 kanban-flow: implement on local
- 2026-11-11 02:34 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-11 03:42 overseer: functional accept — threaded local sort, stale answers dropped, order through viewer/copy/export → 6-done
