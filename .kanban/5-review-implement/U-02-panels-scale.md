---
id: U-02
title: Panels and grid follow the window size
type: build
complexity: standard
depends_on: []
reviews:
  architecture: pending
  code-guidelines: pending
  functional: pending
  test-coverage: pending
---

## Story

As a user who starts the app small and then maximises it, I want the panels and columns to grow with the window, so that the extra space is used.

## Scope

- side panels keep their width as a fraction of the window (resizing by hand stores the new fraction)
- grid column widths: columns that were never resized by hand fill the extra width of the grid when the window grows

## Out of scope

- persisting layout across restarts (fine if it already happens)

## Acceptance criteria

- [ ] kittest: start at 900×600, resize to 1800×1000 → the left and right panels and the editor/grid area all grow (widths compared before/after)
- [ ] a panel resized by hand keeps its new fraction after a window resize (test)
- [ ] a grid opened at 900 px wide fills a 1800 px window after the resize, unless the user resized a column (test)

## Artifacts

- brief (= plan): `.kanban/briefs/U-02.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/U-02-*.md`

## Log

- 2026-11-12 `1-requirement` — from owner feedback and blocked cards on 2026-11-12.
- 2026-11-12 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-12 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 09:38 kanban-flow: implement on sonnet
- 2026-11-12 09:48 kanban-flow: facets accept after 3 round(s) on opus; merged; functional review: overseer
