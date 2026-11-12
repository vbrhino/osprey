---
id: S-05
title: Server health: model and widget
type: build
complexity: standard
depends_on: []
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want a small health indicator in the connection bar, so that I notice a full disk or log before it bites.

## Scope

- new `src/engine/health.rs`
- `src/db/protocol.rs`: `Event::Health`, `Event::HealthFailed`; one ignore arm in `src/ui/app.rs`
- new `src/ui/health_widget.rs`

## Out of scope

- engine queries (S-07..S-09)
- polling (S-10)

## Acceptance criteria

- [x] `Health::worst` orders Bad > Warn > Unknown > Ok; `bytes` formats 0 B, 1023 B, 1,0 KB, 1,5 GB (comma decimal, tested)
- [x] `show_health(ui, None)` draws a grey `?` pill named `Server health unknown`; with a health it draws a pill in the worst level's colour with the headline, named `Server health <level>: <headline>`; a click opens a popup listing every item (label, value, level dot) (kittest test)

## Artifacts

- brief (= plan): `.kanban/briefs/S-05.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/S-05-*.md`

## Log

- 2026-11-11 `1-requirement` — card written from the owner's request of 2026-11-11 evening (dummy-proof Elasticsearch search, server health, easy install).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 21:33 kanban-flow: implement on sonnet
- 2026-11-11 21:39 kanban-flow: facets accept after 1 round(s) on sonnet; merged; functional review: overseer
- 2026-11-11 22:31 overseer: functional accept — round S verified at Merge S-10: live SQL 47, Redis 17, ES 7, UAT 10 green; UAT screenshots show chips → DSL → 2 hits and the health popup → 6-done
