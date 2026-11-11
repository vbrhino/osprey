---
id: S-07
title: Server health: Redis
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

As a user of Redis, I want memory, persistence and clients at a glance, so that I notice eviction or failed saves.

## Scope

- new `src/kv/health.rs`; `KvCommand::Health`; handling in `src/kv/worker.rs`; `tests/live_redis.rs`

## Out of scope

- UI wiring (S-10)

## Acceptance criteria

- [x] `KvCommand::Health` sends `INFO` (not through the gate) and `Event::Health`
- [x] pure `assess(info: &str) -> Health` parses the INFO text (sections, `key:value`, `db0:keys=..`) and applies the architecture's levels (table tests incl. maxmemory 0 = no limit, rdb_last_bgsave_status err → bad)
- [x] live test on 16379 returns items for memory, clients, uptime, persistence and keys

## Artifacts

- brief (= plan): `.kanban/briefs/S-07.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/S-07-*.md`

## Log

- 2026-11-11 `1-requirement` — card written from the owner's request of 2026-11-11 evening (dummy-proof Elasticsearch search, server health, easy install).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 21:49 kanban-flow: implement on sonnet
- 2026-11-11 21:53 kanban-flow: facets accept after 1 round(s) on sonnet; merged; functional review: overseer
- 2026-11-11 22:31 overseer: functional accept — round S verified at Merge S-10: live SQL 47, Redis 17, ES 7, UAT 10 green; UAT screenshots show chips → DSL → 2 hits and the health popup → 6-done
