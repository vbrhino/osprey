---
id: F-27
title: Elasticsearch search profile view
type: build
complexity: standard
depends_on: [S-04]
reviews:
  architecture: pending
  code-guidelines: pending
  functional: pending
  test-coverage: pending
---

## Story

As an Elasticsearch user, I want to see where a search spends time, so that I can make it faster.

## Scope

- `Profile` toggle on a `_search` request adds `"profile": true` and shows a tree per shard with time and percent

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] a bool query with two clauses shows both with times (fixture)
- [ ] the toggle does not alter the editor text
- [ ] a response without a profile section shows a message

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
