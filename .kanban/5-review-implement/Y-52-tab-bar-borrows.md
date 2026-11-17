---
id: Y-52
title: Tab bar borrows its owners
type: build
complexity: mechanical
depends_on: [Y-51]
reviews:
  architecture: pending
  code-guidelines: pending
  functional: pending
  test-coverage: pending
---

## Story

As a user with many tabs and connections, I want the tab bar to cost a lookup per tab, not a scan and two string copies, so that frames stay flat.

## Scope

- `TabOwner` borrows from the profile (`&str`), no `String` clone per tab per frame
- profiles found by id through a map rebuilt when the profiles change, not `iter().find` per tab
- the folder list of the bar is computed when tabs or profiles change, not sorted per frame

## Out of scope

- tab bar look (Y-22 stays)

## Acceptance criteria

- [ ] perf: 50 tabs and 1 000 profiles, frame p95 ≤ 1 ms
- [ ] the Y-22 tab bar tests pass unedited

## Artifacts

- brief (= plan): `.kanban/briefs/Y-52.md`
- design: `.kanban/architecture.md` (section "Performance rules")
- report: `~/Agent/ce/mssql-ui/perf-round.md`
- reports: `.kanban/reports/Y-52-*.md`

## Log

- 2026-11-17 `1-requirement` — Y-48 performance round (`~/Agent/ce/mssql-ui/perf-round.md`), owner 2026-11-16: "ook eens een performantie review ronde houden als refinement" (many connections, clean-up).
- 2026-11-17 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-17 `3-review-plan` — accept.
- 2026-11-17 16:43 kanban-flow: implement on local
- 2026-11-17 17:08 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
