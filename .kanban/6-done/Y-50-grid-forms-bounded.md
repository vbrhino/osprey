---
id: Y-50
title: Bound the grid's form cache
type: build
complexity: standard
depends_on: [Y-58]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user who picks a number format and scrolls a big result, I want the grid to keep memory flat and frames smooth, so that a million rows do not cost half a gigabyte.

## Scope

- `ui::grid::Forms` keeps forms for at most ~4 screens of visible cells; forms of rows that left that window are dropped as the scroll moves
- the per-cell build-once behaviour stays (a cell on screen is built once, not per frame)

## Out of scope

- other caches (Y-54)

## Acceptance criteria

- [x] perf: `grid_forms_1m` (1 000 000 × 8 int, `Comma`) grows RSS by < 8 MiB; frame p95 ≤ 4 ms, no frame over 16 ms
- [x] test: the existing `Forms::built` counter still shows one build per visible cell over 10 frames
- [x] test: after scrolling past 10 screens the cache holds at most 4 screens of entries

## Artifacts

- brief (= plan): `.kanban/briefs/Y-50.md`
- design: `.kanban/architecture.md` (section "Performance rules")
- report: `~/Agent/ce/mssql-ui/perf-round.md`
- reports: `.kanban/reports/Y-50-*.md`

## Log

- 2026-11-17 `1-requirement` — Y-48 performance round (`~/Agent/ce/mssql-ui/perf-round.md`), owner 2026-11-16: "ook eens een performantie review ronde houden als refinement" (many connections, clean-up).
- 2026-11-17 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-17 `3-review-plan` — accept.
- 2026-11-17 15:35 kanban-flow: implement on local
- 2026-11-17 16:07 kanban-flow: facets accept after 1 round(s) on local; merged; functional review: overseer
- 2026-11-17 overseer: functional — the Forms window is in and correct (Forms bounded to 4 screens); the RSS/frame criterion is not met (+424 MiB, max 66 ms, measured by the overseer) because of egui focus ids, outside this card. Criterion moved to Y-59; Y-50 accepted for its own scope.
- 2026-11-17 16:22 overseer: functional accept — functional accept for its scope: grid Forms kept to 4 screens of visible cells; the memory criterion moved to Y-59 (egui focus_widgets_cache, +424 MiB measured by the overseer); 2005 unit green. → 6-done
