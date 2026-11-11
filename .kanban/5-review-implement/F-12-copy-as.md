---
id: F-12
title: Copy selection as IN-list, INSERT, Markdown, JSON
type: build
complexity: standard
depends_on: [S-10]
reviews:
  architecture: pending
  code-guidelines: pending
  functional: pending
  test-coverage: pending
---

## Story

As a developer, I want to copy cells straight into a query or a ticket, so that I stop hand-editing quotes.

## Scope

- grid selection menu `Copy as` → `IN (...)`, INSERT statements, Markdown table, JSON

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] NULLs become `NULL`, quotes doubled, numeric columns unquoted (tested)
- [ ] column order follows the grid; 100 000 cells copy without a UI stall

## Artifacts

- brief (= plan): `.kanban/briefs/F-12.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/F-12-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable reviews of 2026-11-11 (Z backlog advice; features graded ≥ 3.0 on five criteria).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 23:41 kanban-flow: implement on sonnet
- 2026-11-11 23:48 kanban-flow: facets accept after 2 round(s) on sonnet; merged; functional review: overseer
