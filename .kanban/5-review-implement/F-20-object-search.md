---
id: F-20
title: Search everywhere incl. source text
type: build
complexity: standard
depends_on: [F-19]
reviews:
  architecture: pending
  code-guidelines: pending
  functional: pending
  test-coverage: pending
---

## Story

As a developer, I want to find every proc, view or column that mentions a word, so that impact analysis is one search.

## Scope

- palette mode `Search everywhere`: names, column names and `sys.sql_modules.definition LIKE` across chosen databases; Enter opens the definition at the match

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] a string inside a proc body finds the proc (live test)
- [ ] results stream per database; cancel stops the rest
- [ ] each match shows database.schema.object and kind

## Artifacts

- brief (= plan): `.kanban/briefs/F-20.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/F-20-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable reviews of 2026-11-11 (Z backlog advice; features graded ≥ 3.0 on five criteria).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 00:22 kanban-flow: implement on sonnet
- 2026-11-12 00:35 kanban-flow: facets accept after 3 round(s) on opus; merged; functional review: overseer
