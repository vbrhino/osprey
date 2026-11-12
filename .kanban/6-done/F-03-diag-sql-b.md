---
id: F-03
title: Diagnostics: top queries, database properties, Query Store, jobs, deadlocks
type: build
complexity: standard
depends_on: [F-02]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a developer or DBA, I want the expensive queries, regressions, jobs and deadlocks bundled, so that performance work starts with facts.

## Scope

- `diagnostics/mssql/{top-queries-cpu,top-queries-reads,database-properties,query-store-top,query-store-regressed,agent-jobs,deadlocks}.sql`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [x] top queries (`sys.dm_exec_query_stats` grouped by `query_hash`, statement text, averages, `creation_time`) by CPU and by logical reads
- [x] database properties: compatibility, recovery model, collation, RCSI, Query Store state, files with growth, last full/diff/log backup with age (msdb; `n/a` when unreadable)
- [x] Query Store top consumers and regressed queries (last hour vs previous 7 days) from `sys.query_store_*`; with Query Store off the result says so (one row) instead of failing
- [x] agent jobs: name, enabled, last outcome, duration, next run, running now (msdb `sysjobs`, `sysjobhistory`, `sysjobactivity`, `sysjobschedules`); deadlocks: `sys.fn_xe_file_target_read_file('system_health*.xel', …)` filtered on `xml_deadlock_report`, last 24 h, time and victim columns plus the XML
- [x] each passes the gate test and runs on 14330 (Agent/Query Store may be empty there: assert columns, not rows)

## Artifacts

- brief (= plan): `.kanban/briefs/F-03.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/F-03-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable reviews of 2026-11-11 (Z backlog advice; features graded ≥ 3.0 on five criteria).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 10:02 kanban-flow: implement on sonnet
- 2026-11-12 10:16 kanban-flow: facets accept after 3 round(s) on opus; merged; functional review: overseer
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
