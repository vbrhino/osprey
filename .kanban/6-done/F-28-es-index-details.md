---
id: F-28
title: Elasticsearch index details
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

As an Elasticsearch user, I want an index's settings, mapping, aliases and size in one view, so that I understand an index without five requests.

## Scope

- index tab → Details: settings (shards, replicas, refresh), mapping as field table (type, analyzer, index, doc_values, dotted multi-fields), aliases with filters, docs and store size

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [x] nested and multi-fields show with dotted paths (fixture)
- [x] sizes human-readable
- [x] works on a read-only profile; live test on 19200

## Artifacts

- brief (= plan): `.kanban/briefs/F-28.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/F-28-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable reviews of 2026-11-11 (Z backlog advice; features graded ≥ 3.0 on five criteria).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 00:29 kanban-flow: implement on sonnet
- 2026-11-12 00:41 kanban-flow: STOPPED for the overseer: rework round 3 ended without a report
- 2026-11-12 overseer: back to implement after the night run stopped (weekly usage limit at ~01:00 made workers end without a report).
- 2026-11-12 09:03 kanban-flow: implement on sonnet
- 2026-11-12 09:05 kanban-flow: facets accept after 1 round(s) on sonnet; merged; functional review: overseer
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
