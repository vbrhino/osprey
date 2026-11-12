---
id: F-22
title: FK navigation from a cell
type: build
complexity: standard
depends_on: [F-21]
reviews:
  architecture: pending
  code-guidelines: pending
  functional: pending
  test-coverage: pending
---

## Story

As a developer, I want to jump from a foreign key to its row and back, so that following data is a click.

## Scope

- table tab FK cell → `Go to referenced row` (parent table tab with filter chips); PK cell → `Referencing rows` per child table

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] a composite FK filters on all columns; a NULL FK shows no action (tested)
- [ ] the new tab shows its chips; works across schemas (live test)

## Artifacts

- brief (= plan): `.kanban/briefs/F-22.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/F-22-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable reviews of 2026-11-11 (Z backlog advice; features graded ≥ 3.0 on five criteria).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 09:15 kanban-flow: implement on sonnet
- 2026-11-12 09:24 kanban-flow: facets accept after 2 round(s) on sonnet; merged; functional review: overseer
