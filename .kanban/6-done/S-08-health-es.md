---
id: S-08
title: Server health: Elasticsearch
type: build
complexity: standard
depends_on: [S-05]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user of Elasticsearch, I want cluster status, disk and heap at a glance, so that I notice a yellow cluster or a filling disk.

## Scope

- new `src/es/health.rs`; `EsCommand::Health`; handling in `src/es/worker.rs`; `tests/live_es.rs`

## Out of scope

- UI wiring (S-10)

## Acceptance criteria

- [x] `EsCommand::Health` sends the three GETs of the architecture and `Event::Health`; one failing call becomes an `n/a` item
- [x] pure `assess(health, allocation, nodes_stats: &serde_json::Value) -> Health` applies the levels (table tests: yellow → warn, red → bad, disk 87 % → warn, 92 % → bad, heap 80 % → warn)
- [x] live test on 19200 returns status, disk and heap items (a single-node cluster with replicas may be yellow: assert the item exists, not its level)

## Artifacts

- brief (= plan): `.kanban/briefs/S-08.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/S-08-*.md`

## Log

- 2026-11-11 `1-requirement` — card written from the owner's request of 2026-11-11 evening (dummy-proof Elasticsearch search, server health, easy install).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 21:53 kanban-flow: implement on sonnet
- 2026-11-11 22:00 kanban-flow: facets accept after 1 round(s) on sonnet; merged; functional review: overseer
- 2026-11-11 22:31 overseer: functional accept — round S verified at Merge S-10: live SQL 47, Redis 17, ES 7, UAT 10 green; UAT screenshots show chips → DSL → 2 hits and the health popup → 6-done
