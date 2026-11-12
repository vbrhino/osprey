---
id: F-11
title: AI: explain this plan
type: build
complexity: standard
depends_on: [F-10]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a developer, I want the assistant to read my plan, so that I get a likely cause and fix in plain words.

## Scope

- a button on the plan view builds a compact summary (operators, costs, warnings, missing indexes, skew; no row data; literals masked) and sends it through the existing AI path

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [x] a local-only profile never calls a remote provider (tested)
- [x] the prompt is viewable before sending
- [x] the summary stays under a fixed budget (tested); an estimated plan yields no actual-row claims

## Artifacts

- brief (= plan): `.kanban/briefs/F-11.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/F-11-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable reviews of 2026-11-11 (Z backlog advice; features graded ≥ 3.0 on five criteria).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 00:06 kanban-flow: implement on sonnet
- 2026-11-12 00:12 kanban-flow: facets accept after 1 round(s) on sonnet; merged; functional review: overseer
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
