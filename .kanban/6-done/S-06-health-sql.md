---
id: S-06
title: Server health: SQL Server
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

As a developer on a client's SQL Server, I want disk, log and backup state at a glance, so that I can warn a DBA before the log fills up.

## Scope

- new `src/db/health.rs`; `Command::Health` in `src/db/protocol.rs`; handling in `src/db/worker.rs`; `tests/live.rs`

## Out of scope

- UI wiring (S-10)

## Acceptance criteria

- [x] `Command::Health` runs the fixed queries of the architecture one by one on the open connection, outside the read-only gate, and sends `Event::Health`; a query refused for permissions becomes an item `n/a (needs VIEW SERVER STATE)` (or the permission the error names) and the others still report
- [x] pure `assess(raw: &SqlHealthRaw) -> Health` applies the levels of the architecture (table tests: 15 % free → warn, 8 % → bad, log 96 % → bad, FULL with last log backup 30 h ago → warn, 2 blocked → warn); headline = the most severe item, else `disk <n> % free`
- [x] live test on 14330: Health on `master` and on a user database returns items for uptime, disk, log, recovery model and blocked requests

## Artifacts

- brief (= plan): `.kanban/briefs/S-06.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/S-06-*.md`

## Log

- 2026-11-11 `1-requirement` — card written from the owner's request of 2026-11-11 evening (dummy-proof Elasticsearch search, server health, easy install).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 21:39 kanban-flow: implement on sonnet
- 2026-11-11 21:49 kanban-flow: facets accept after 2 round(s) on sonnet; merged; functional review: overseer
- 2026-11-11 22:31 overseer: functional accept — round S verified at Merge S-10: live SQL 47, Redis 17, ES 7, UAT 10 green; UAT screenshots show chips → DSL → 2 hits and the health popup → 6-done
