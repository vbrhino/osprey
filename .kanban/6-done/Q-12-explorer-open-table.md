---
id: Q-12
title: Explorer: click a table name to open it
type: build
complexity: standard
depends_on: [Q-03]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want a click on a table or view name to open its rows, and the arrow to show its columns, so that the most common action is one click.

## Scope

- `src/ui/explorer.rs`: `ExplorerAction::OpenTable`, table/view rows
- elsewhere only the compile fix the signature change forces (callers, struct literals, test helpers)

## Out of scope

- what the app does with it (Q-24)

## Acceptance criteria

- [x] a table or view row is an arrow (toggles the columns, lazy-loaded as now) plus a clickable name; a click on the name returns `OpenTable { database, schema, name }` and does not toggle
- [x] the context menu keeps Select top 1000, Copy name, Favorite, Script definition
- [x] an explorer test drives a click on a table name and finds exactly one `OpenTable` with the right parts

## Artifacts

- brief (= plan): `.kanban/briefs/Q-12.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/Q-12-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's third feedback round (table click opens rows, sort, filter, nicer UI with pills, IntelliJ-style connections tree, Redis as a datasource).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 00:54 kanban-flow: implement on local
- 2026-11-11 01:25 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-11 03:42 overseer: functional accept — name click opens, arrow toggles, menu kept → 6-done
