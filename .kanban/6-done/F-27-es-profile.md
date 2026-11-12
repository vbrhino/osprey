---
id: F-27
title: Elasticsearch search profile view
type: build
complexity: standard
depends_on: [S-04]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As an Elasticsearch user, I want to see where a search spends time, so that I can make it faster.

## Scope

- `Profile` toggle on a `_search` request adds `"profile": true` and shows a tree per shard with time and percent

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [x] a bool query with two clauses shows both with times (fixture)
- [x] the toggle does not alter the editor text
- [x] a response without a profile section shows a message

## Artifacts

- brief (= plan): `.kanban/briefs/F-27.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/F-27-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable reviews of 2026-11-11 (Z backlog advice; features graded ≥ 3.0 on five criteria).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 00:22 kanban-flow: implement on sonnet
- 2026-11-12 00:29 kanban-flow: facets accept after 2 round(s) on sonnet; merged; functional review: overseer
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
