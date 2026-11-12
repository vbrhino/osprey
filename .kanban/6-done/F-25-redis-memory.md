---
id: F-25
title: Redis memory analysis
type: build
complexity: standard
depends_on: [F-04]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a Redis user, I want the biggest keys and namespaces, so that I find what eats memory.

## Scope

- `Analyse` on a Redis connection: sampled SCAN (default 10 000 keys, throttled pipelines) with `TYPE`, `MEMORY USAGE`, `TTL`; memory per type, top 20 keys, top namespaces, keys without TTL

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [x] states sample size and that totals are extrapolated
- [x] cancel stops scanning; never `KEYS *`
- [x] the largest key of a test set ranks first (live test)

## Artifacts

- brief (= plan): `.kanban/briefs/F-25.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/F-25-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable reviews of 2026-11-11 (Z backlog advice; features graded ≥ 3.0 on five criteria).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 00:13 kanban-flow: implement on sonnet
- 2026-11-12 00:22 kanban-flow: facets accept after 2 round(s) on sonnet; merged; functional review: overseer
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
