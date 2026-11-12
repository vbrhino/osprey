---
id: F-19
title: Table details panel
type: build
complexity: standard
depends_on: [S-10]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a developer, I want a table's columns, indexes, keys and size in one view, so that I understand a table without scripting it.

## Scope

- table tab gets a Details view: columns (type, nullable, default, identity), indexes (keys, includes, unique, filter), FKs in/out, triggers, row count, data/index MB

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [x] a composite FK shows all column pairs; included columns apart from keys
- [x] size falls back to row count without `VIEW DATABASE STATE`
- [x] loads once per open; live test on demo_shop.sales.orders

## Artifacts

- brief (= plan): `.kanban/briefs/F-19.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/F-19-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable reviews of 2026-11-11 (Z backlog advice; features graded ≥ 3.0 on five criteria).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 00:13 kanban-flow: implement on sonnet
- 2026-11-12 00:22 kanban-flow: facets accept after 2 round(s) on sonnet; merged; functional review: overseer
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
