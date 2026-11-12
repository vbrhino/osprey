---
id: T-08
title: Grid lays out only visible columns
type: build
complexity: hard
tier: opus
depends_on: [S-04]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user of tables with hundreds of columns, I want scrolling under 8 ms per frame, so that wide tables are smooth.

## Scope

- `show_grid` takes `widths: &mut [f32]`; visible column range from the clip rect and cumulative widths; row number, leading spacer, visible columns `Column::exact`, trailing spacer; own resize handle writing to `widths`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [x] `grid_wide_scroll` p95 ≤ 8 ms at 200 columns; new `grid_wide_hscroll` ≤ 8 ms
- [x] a test drags a column wider, scrolls it out and back, and finds the width kept
- [x] arrow key to an off-screen column scrolls it into view (tested)
- [x] UAT stays green

## Artifacts

- brief (= plan): `.kanban/briefs/T-08.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/T-08-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable reviews of 2026-11-11 (Z backlog advice; features graded ≥ 3.0 on five criteria).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 00:50 kanban-flow: implement on opus
- 2026-11-12 00:52 kanban-flow: STOPPED for the overseer: implement ended rc=3 (no report)
- 2026-11-12 overseer: back to implement after the night run stopped (weekly usage limit at ~01:00 made workers end without a report).
- 2026-11-12 09:19 kanban-flow: implement on opus
- 2026-11-12 09:31 kanban-flow: STOPPED for the overseer: merge conflict
- 2026-11-12 overseer: merge conflict with build; steered: merge build and keep both sides.
- 2026-11-12 10:05 kanban-flow: implement on opus
- 2026-11-12 10:10 kanban-flow: facets accept after 1 round(s) on opus; merged; functional review: overseer
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
