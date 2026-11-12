---
id: V-02
title: Row limit: setting and the paused bar
type: build
complexity: standard
depends_on: [V-01]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want to see that a result was paused and load more or all with one click, so that the limit never hides data from me.

## Scope

- setting `Row limit` (default 100 000, 0 = none) in settings and store
- each SQL run starts with allowance = limit; `Paused` shows the bar `Paused at N rows — Load N more · Load all · Stop`
- Load more raises the allowance by the limit; Stop cancels; Load all goes through V-03 (until then: lifts the allowance after a plain confirm)

## Out of scope

- the count (V-03)

## Acceptance criteria

- [x] test with a fake handle: `Paused` shows the bar with the formatted count; Load more raises the allowance by the limit; Stop raises cancel and the status reads `stopped at N rows`
- [x] limit 0 starts with no allowance (unlimited); the setting survives a restart (store test)
- [x] the export dialog notes `exports the N loaded rows` while paused (test)

## Artifacts

- brief (= plan): `.kanban/briefs/V-02.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/V-02-*.md`

## Log

- 2026-11-12 `1-requirement` — from the owner's decisions of 2026-11-12 (row limit 100 000 with load more / load all after a count; keep the tiberius patch maintainable).
- 2026-11-12 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-12 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 16:07 kanban-flow: implement on sonnet
- 2026-11-12 16:13 kanban-flow: facets accept after 2 round(s) on sonnet; merged; functional review: overseer
- 2026-11-12 16:21 overseer: functional accept — verified 2026-11-12 16:20: 1457 unit, live SQL 105 (pause, load more, count) / Redis 30 / ES 13, UAT 13 → 6-done
