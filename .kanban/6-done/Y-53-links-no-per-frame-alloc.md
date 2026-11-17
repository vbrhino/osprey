---
id: Y-53
title: No allocation per link per frame
type: build
complexity: mechanical
depends_on: [Y-52]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user with many connections open, I want the frame cost not to grow with string copies per link, so that twenty links feel like one.

## Scope

- `show_panels` hands the trees borrowed `&str` database names instead of a per-frame `HashMap<i64, String>`
- the connection bar borrows server and database names instead of cloning them per frame

## Out of scope

- worker threads

## Acceptance criteria

- [x] perf: 50 links open, idle frame p95 ≤ 1 ms
- [x] test: drawing 10 frames with 20 links allocates no `String` for link state (a counting allocator in the test, or a debug counter on the clone sites)

## Artifacts

- brief (= plan): `.kanban/briefs/Y-53.md`
- design: `.kanban/architecture.md` (section "Performance rules")
- report: `~/Agent/ce/mssql-ui/perf-round.md`
- reports: `.kanban/reports/Y-53-*.md`

## Log

- 2026-11-17 `1-requirement` — Y-48 performance round (`~/Agent/ce/mssql-ui/perf-round.md`), owner 2026-11-16: "ook eens een performantie review ronde houden als refinement" (many connections, clean-up).
- 2026-11-17 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-17 `3-review-plan` — accept.
- 2026-11-17 17:08 kanban-flow: implement on local
- 2026-11-17 17:54 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-17 18:01 overseer: functional accept — functional accept: trees and connection bar borrow database/server names, no per-frame HashMap<i64,String>; 50 links idle median 0.30 ms measured by the overseer; 2019 unit green. → 6-done
