---
id: F-02
title: Diagnostics: locks, open transactions, waits, index usage, missing indexes
type: build
complexity: standard
depends_on: [F-01]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a developer or DBA, I want the usual SQL Server health queries bundled, so that locks, waits and index advice are one click away.

## Scope

- `diagnostics/mssql/{locks,open-transactions,waits,index-usage,missing-indexes}.sql`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [x] locks: grouped by session, resource type, object/index name, mode, status with a count (`sys.dm_tran_locks` × `sys.partitions`/`sys.objects`, `GROUP BY`); WAIT rows first
- [x] open transactions: start time, age, log bytes, database, last statement, sleeping, `is_me` (`sys.dm_tran_session_transactions`, `sys.dm_tran_active_transactions`, `sys.dm_tran_database_transactions`) plus `log_reuse_wait_desc` per database
- [x] waits: `sys.dm_os_wait_stats` without benign waits (a fixed exclusion list), `delta-key: wait_type`; missing indexes: improvement measure `avg_total_user_cost * avg_user_impact * (user_seeks + user_scans)`, a `create_index` column with equality, then inequality columns, then INCLUDE, plus the engine start time; index usage: left join from `sys.indexes`, `unused` when reads = 0 and updates > 0 except PK/unique
- [x] each script passes the gate test and runs on 14330 with its columns (live test per script)

## Artifacts

- brief (= plan): `.kanban/briefs/F-02.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/F-02-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable reviews of 2026-11-11 (Z backlog advice; features graded ≥ 3.0 on five criteria).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 23:27 kanban-flow: implement on sonnet
- 2026-11-11 23:36 kanban-flow: STOPPED for the overseer: merge conflict
- 2026-11-12 overseer: back to implement after the night run stopped (weekly usage limit at ~01:00 made workers end without a report).
- 2026-11-12 09:01 kanban-flow: implement on sonnet
- 2026-11-12 09:03 kanban-flow: STOPPED for the overseer: merge conflict
- 2026-11-12 overseer: merge conflict with build; steered: merge build and keep both sides.
- 2026-11-12 09:58 kanban-flow: implement on sonnet
- 2026-11-12 10:02 kanban-flow: facets accept after 1 round(s) on sonnet; merged; functional review: overseer
- 2026-11-12 11:13 overseer: functional accept — verified 2026-11-12 on build 9ff393a: 1414 unit, live SQL 86 / Redis 30 / ES 13, UAT 13 green; perf suites within budget (editor_type_50k → U-05) → 6-done
