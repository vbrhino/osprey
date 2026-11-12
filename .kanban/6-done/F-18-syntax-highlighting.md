---
id: F-18
title: Syntax highlighting
type: build
complexity: standard
depends_on: [F-17]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want keywords, strings and comments coloured, so that scripts are readable.

## Scope

- SQL via the existing lexer, redis-cli lines, console request lines + JSON bodies; only visible lines laid out; colours from `ui::theme`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [x] a 50 000-line script scrolls at 60 fps (perf_frames scenario ≤ 16 ms)
- [x] a multi-line comment colours correctly when its start is off-screen (tested)
- [x] matching bracket highlighted

## Artifacts

- brief (= plan): `.kanban/briefs/F-18.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/F-18-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable reviews of 2026-11-11 (Z backlog advice; features graded ≥ 3.0 on five criteria).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 10:55 kanban-flow: implement on sonnet
- 2026-11-12 11:09 kanban-flow: facets accept after 3 round(s) on opus; merged; functional review: overseer
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
