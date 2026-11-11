---
id: S-09
title: Server health in the connection bar
type: build
complexity: standard
depends_on: [S-04, S-06, S-07, S-08]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want the health pill to stay current for the connection I look at, so that it is useful without asking.

## Scope

- `src/ui/link.rs`: `Backend::health()`, `Link.health: Option<Health>`
- `src/ui/app/**`: poll and show
- `src/ui/settings.rs`: `Server health` on/off (default on)
- a UAT screenshot step

## Out of scope

- history of figures

## Acceptance criteria

- [x] on `Connected` and then every 60 s each open link is asked for health (not while a health request of that link is pending); `Event::Health` stores it on the link; `HealthFailed` keeps the last figures and marks the pill unknown (tested with fake handles and a fake clock or `ctx.input(|i| i.time)`)
- [x] the connection bar shows `show_health` for the active tab's link at its right end; switching tabs switches the figures (tested)
- [x] the setting off stops polling and hides the pill (tested)
- [x] UAT scenarios that connect take a screenshot with the pill visible; one scenario opens the popup on SQL Server and asserts an item `Log` exists

## Artifacts

- brief (= plan): `.kanban/briefs/S-09.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/S-09-*.md`

## Log

- 2026-11-11 `1-requirement` — card written from the owner's request of 2026-11-11 evening (dummy-proof Elasticsearch search, server health, easy install).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 22:13 kanban-flow: implement on sonnet
- 2026-11-11 22:20 kanban-flow: facets accept after 1 round(s) on sonnet; merged; functional review: overseer
- 2026-11-11 22:31 overseer: functional accept — round S verified at Merge S-10: live SQL 47, Redis 17, ES 7, UAT 10 green; UAT screenshots show chips → DSL → 2 hits and the health popup → 6-done
