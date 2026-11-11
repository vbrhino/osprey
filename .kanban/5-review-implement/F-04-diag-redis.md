---
id: F-04
title: Diagnostics: Redis slow log, clients, command stats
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

As a Redis user, I want slow commands, clients and command stats as tables, so that I find what loads the cache.

## Scope

- `diagnostics/redis/{slowlog,clients,commandstats,config}.redis`
- `src/kv/reply.rs`: shapes for `SLOWLOG GET`, `CLIENT LIST`, `INFO commandstats`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] slow log: id, time, duration µs, command, client; `CLIENT LIST` → one row per client with its `key=value` fields as columns; `INFO commandstats` → command, calls, usec, usec per call
- [ ] the slow-log threshold (`CONFIG GET slowlog-log-slower-than`) is a second set
- [ ] runs on a read-only profile without override; live test on 16379

## Artifacts

- brief (= plan): `.kanban/briefs/F-04.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/F-04-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable reviews of 2026-11-11 (Z backlog advice; features graded ≥ 3.0 on five criteria).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 23:28 kanban-flow: implement on sonnet
- 2026-11-11 23:34 kanban-flow: facets accept after 2 round(s) on sonnet; merged; functional review: overseer
