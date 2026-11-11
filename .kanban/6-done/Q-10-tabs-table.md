---
id: Q-10
title: Tabs: table tabs and local sort state
type: build
complexity: standard
depends_on: [Q-03, Q-08]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want a table I open to get its own tab, reused when I open it again, so that browsing tables never overwrites the query I am typing.

## Scope

- `src/ui/tabs.rs`: `Tab.table`, `Tab.order`, `Tabs::open_table`
- elsewhere only the compile fix the signature change forces (callers, struct literals, test helpers)

## Out of scope

- profile binding (Q-14)
- running the query (Q-24)

## Acceptance criteria

- [x] `open_table` adds a tab titled `schema.table` with the editor text `query.sql()` and `table: Some(query)`, makes it active and returns its index
- [x] opening the same database/schema/table again focuses that tab (no second tab), keeps its filters and order
- [x] a different table opens a second tab; a free query tab is never reused for a table
- [x] when the editor text of a table tab no longer equals its `TableQuery::sql()` after a frame, `table` becomes None (pure check in a `Tab` method, tested)
- [x] `start` clears `order`; the tab's local sort survives switching tabs

## Artifacts

- brief (= plan): `.kanban/briefs/Q-10.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/Q-10-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's third feedback round (table click opens rows, sort, filter, nicer UI with pills, IntelliJ-style connections tree, Redis as a datasource).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 00:05 kanban-flow: implement on local
- 2026-11-11 00:30 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-11 03:42 overseer: functional accept — open/refocus, never reuses free tab, edit detaches table → 6-done
