---
id: R-26
title: The environment pill has an accessible name
type: build
complexity: mechanical
depends_on: []
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a screen-reader user and as a UI test, I want the environment pill (`tst`, `prod`) announced, so that a production connection is not marked by colour alone.

## Scope

- `src/ui/theme.rs`: `pill`

## Out of scope

- visual change

## Acceptance criteria

- [x] `pill(ui, text, color)` returns a response whose `WidgetInfo` is a `Label` named `environment <text>` (e.g. `environment prod`)
- [x] a kittest test finds `environment prod` by label after drawing a pill

## Artifacts

- brief (= plan): `.kanban/briefs/R-26.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/R-26-*.md`

## Log

- 2026-11-11 `1-requirement` — found by UAT scenario run R-09 (2026-11-11).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 14:20 kanban-flow: implement on local
- 2026-11-11 14:31 kanban-flow: facets accept after 1 round(s) on sonnet; merged; functional review: overseer
- 2026-11-11 14:50 overseer: functional accept — pill named environment <env> → 6-done
