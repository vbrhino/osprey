---
id: U-01
title: Polish: chips wrap, backup levels, pill size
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

As a user, I want every filter chip visible, a missing full backup flagged and the health pill readable, so that the new views work at a glance.

## Scope

- `src/ui/filter_bar.rs`: chips wrap to the next line (`ui.horizontal_wrapped`)
- `src/db/health.rs`: `Last full backup never` or older than 7 days → warn
- `src/ui/health_widget.rs`: pill text at the body size of the bar

## Out of scope

- anything else

## Acceptance criteria

- [x] a filter bar with four chips in a 600-pt panel shows all four (kittest: each chip's value box is found)
- [x] `assess` with no full backup → warn (table test)
- [x] the pill text uses the same font size as the bar's other labels (test on the galley size)

## Artifacts

- brief (= plan): `.kanban/briefs/U-01.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/U-01-*.md`

## Log

- 2026-11-11 `1-requirement` — from the overseer's functional review of round S (UAT screenshots).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 09:37 kanban-flow: implement on sonnet
- 2026-11-12 09:41 kanban-flow: facets accept after 1 round(s) on sonnet; merged; functional review: overseer
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
