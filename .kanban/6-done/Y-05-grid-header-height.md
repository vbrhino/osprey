---
id: Y-05
title: Grid header no longer clipped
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

As a user, I want to read the full column headers, so that the grid looks right.

## Scope

- header height derived from text height plus button padding
- same cause fixed in the trees if present

## Out of scope

- body row height
- header styling

## Acceptance criteria

- [x] kittest: the header label rect of a column lies inside its header cell rect (fails on the old height)
- [x] kittest: clicking a header still sorts and right-click still offers the filter menu
- [x] UAT render of a grid shows full-height headers (overseer checks the PNG)

## Artifacts

- brief (= plan): `.kanban/briefs/Y-05.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/Y-05-*.md`

## Log

- 2026-11-13 `1-requirement` — owner feedback 2026-11-13 (WSL): Ctrl+A closes the app; clipped headers; long index names; row select/copy; ES hits without visible match.
- 2026-11-13 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-13 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-13 11:44 kanban-flow: implement on sonnet
- 2026-11-13 11:47 kanban-flow: facets accept after 1 round(s) on sonnet; merged; functional review: overseer
- 2026-11-13 13:20 overseer: functional accept — functional accept: header height = text + 2x button padding; UAT renders show full headers; 1545 unit + UAT green (two timing tests flaked under parallel load, green on rerun). → 6-done
