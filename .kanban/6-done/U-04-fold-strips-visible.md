---
id: U-04
title: Folded panels: a strip you cannot miss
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

As a user who folded a panel away, I want an obvious way back, so that I never hunt for a tiny caret.

## Scope

- the strip of a folded panel is ~28 px wide, full height, slightly lighter than the panel ground, with the panel's icon (PLUGS for connections, CLOCK_COUNTER_CLOCKWISE for History/AI) and the caret, hover highlight over the whole strip, and its name as vertical or tooltip text; a click anywhere on the strip unfolds

## Out of scope

- other layout

## Acceptance criteria

- [x] the UAT screenshot `folded_panels_leave_a_strip_that_brings_them_back/02-both-folded.png` shows both strips with their icons clearly
- [x] a click in the middle of a strip (not on the caret) unfolds the panel (kittest)
- [x] the strips keep their accessible names `Show connections` / `Show history and AI`

## Artifacts

- brief (= plan): `.kanban/briefs/U-04.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/U-04-*.md`

## Log

- 2026-11-12 `1-requirement` — from the overseer's review of 2026-11-12 (UAT screenshot, perf suite).
- 2026-11-12 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-12 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 11:28 kanban-flow: implement on sonnet
- 2026-11-12 11:30 kanban-flow: facets accept after 1 round(s) on sonnet; merged; functional review: overseer
- 2026-11-12 11:43 overseer: functional accept — final verification 2026-11-12: 1441 unit, live SQL 99 / Redis 30 / ES 13, UAT 13, perf all within budget (editor_type_50k 79 → 3,1 ms); A-13 needed a flush-order follow-up → 6-done
