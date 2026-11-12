---
id: T-01
title: History rows cut long queries before the time label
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

As a user, I want a long query in History to end in … before its labels, so that the text does not run into them.

## Scope

- `src/ui/history.rs` `show_row`: right-aligned labels first, the preview gets the rest with `.truncate()`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [x] a unit test with a 400-character query in a 300-pt panel shows the preview rect ending left of the run-count label
- [x] hover text is the full query
- [x] a UAT screenshot of a long history row shows no overlap

## Artifacts

- brief (= plan): `.kanban/briefs/T-01.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/T-01-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable reviews of 2026-11-11 (Z backlog advice; features graded ≥ 3.0 on five criteria).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 00:41 kanban-flow: implement on sonnet
- 2026-11-12 00:45 kanban-flow: STOPPED for the overseer: implement ended rc=3 (no report)
- 2026-11-12 overseer: back to implement after the night run stopped (weekly usage limit at ~01:00 made workers end without a report).
- 2026-11-12 09:05 kanban-flow: implement on sonnet
- 2026-11-12 09:09 kanban-flow: facets accept after 1 round(s) on sonnet; merged; functional review: overseer
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
