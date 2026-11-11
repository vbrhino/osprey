---
id: F-05
title: Diagnostics: Elasticsearch shards, allocation, index details
type: build
complexity: standard
depends_on: [F-01]
reviews:
  architecture: pending
  code-guidelines: pending
  functional: pending
  test-coverage: pending
---

## Story

As an Elasticsearch user, I want shards, unassigned reasons and index settings as tables, so that a yellow cluster explains itself.

## Scope

- `diagnostics/elasticsearch/{shards,allocation-explain,indices,nodes}.es`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] shards: `GET /_cat/shards?format=json` with state; allocation explain (`GET /_cluster/allocation/explain`, a 400 "no unassigned shards" becomes a one-row message); indices with settings (shards, replicas, refresh) and stats; nodes with heap and disk
- [ ] all pass the gate; live test on 19200

## Artifacts

- brief (= plan): `.kanban/briefs/F-05.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/F-05-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable reviews of 2026-11-11 (Z backlog advice; features graded ≥ 3.0 on five criteria).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 23:34 kanban-flow: implement on sonnet
- 2026-11-11 23:41 kanban-flow: STOPPED for the overseer: verify red after merge
