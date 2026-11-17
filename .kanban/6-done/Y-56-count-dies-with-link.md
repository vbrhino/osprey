---
id: Y-56
title: A row count dies with its link
type: build
complexity: standard
depends_on: [Y-55]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user who disconnects during a slow count, I want the count's thread and connection gone too, so that nothing keeps talking to the server after I closed the link.

## Scope

- `db::count::spawn` takes a cancel flag (as the query cancel does); closing the link sets it
- the count's own connection is closed when cancelled; the thread ends within a second

## Out of scope

- the count's SQL

## Acceptance criteria

- [x] live (14330): a count over a slow query (`WAITFOR DELAY '00:00:05'` in a test view or a CTE) cancelled by closing the link leaves no extra thread after 1 s and no session left on the server (`sys.dm_exec_sessions` for the app's program name)
- [x] test: a count answer arriving after the link closed is dropped, not shown

## Artifacts

- brief (= plan): `.kanban/briefs/Y-56.md`
- design: `.kanban/architecture.md` (section "Performance rules")
- report: `~/Agent/ce/mssql-ui/perf-round.md`
- reports: `.kanban/reports/Y-56-*.md`

## Log

- 2026-11-17 `1-requirement` — Y-48 performance round (`~/Agent/ce/mssql-ui/perf-round.md`), owner 2026-11-16: "ook eens een performantie review ronde houden als refinement" (many connections, clean-up).
- 2026-11-17 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-17 `3-review-plan` — accept.
- 2026-11-17 18:18 kanban-flow: implement on local
- 2026-11-17 19:24 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-17 19:30 overseer: functional accept — functional accept: a count takes a cancel flag set when its link closes; its connection and session end (live: closing_the_link_ends_a_running_count_and_its_session, a_count_cancelled_while_it_connects_ends_within_a_second); late answers dropped; 2031 unit green. → 6-done
