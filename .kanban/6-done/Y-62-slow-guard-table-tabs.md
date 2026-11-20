---
id: Y-62
title: Ask before a table-tab sort or filter that scans a big table
type: build
complexity: hard
depends_on: [Y-61]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user on a large production table, I want Osprey to warn me before a sort or filter that reads the whole table, so that one click does not start a minutes-long scan on a shared server.

## Scope

- index facts (`IndexLeads`) read once per table tab on the reading connection when it opens (the query in the design doc §5), row count from `DbObject.rows` else `row_count_query`
- pure `sql::slow::slow_reason` with the rules of the architecture section
- `run_table_query` asks `ConfirmKind::Slow` when there is a reason and the table is not in the session don't-ask set
- app setting `slow_rows` (default 1 000 000, 0 = off) in Preferences

## Out of scope

- typed SQL and free query tabs
- estimated plans (SHOWPLAN)
- index glyph in headers
- persisting don't-ask
- Redis / Elasticsearch

## Acceptance criteria

- [x] unit (`slow_reason`): sort on a column no index leads → reason; sort on a leading column → none; `Like` on an indexed column → reason; one seekable AND-ed filter → none; columnstore → none; rows under threshold, unknown rows, threshold 0 → none
- [x] kittest: a header click on a 2 000 000-row table with no index on the column shows the dialog; Cancel sends nothing; Run anyway sends the sort; with the checkbox the next sort on that table runs without asking
- [x] kittest: a header click on a small table or an indexed column runs at once (no dialog)
- [x] live (14330): on a seeded `guard.dbo.big` (2 000 000 rows, PK on id) the index facts list `id` only; sorting on `note` asks, on `id` does not
- [x] index facts are one query per opened tab (counter), none per click

## Artifacts

- brief (= plan): `.kanban/briefs/Y-62.md`
- design: `.kanban/architecture.md` (section "Slow query guard")
- renders: https://claude.ai/artifact/6zagTYnHF4w8J5a5HwkWji
- reports: `.kanban/reports/Y-62-*.md`

## Log

- 2026-11-20 `1-requirement` — owner 2026-11-20 on the options page https://claude.ai/artifact/6zagTYnHF4w8J5a5HwkWji (4 explorer agents; notes `~/Agent/ce/mssql-ui/design-type-to-find.md`, `design-slow-query-guard.md`, `audit-cursors.md`): "Ik volg de aanraders" = cursor (always), T:A speed search, Q:A metadata slow guard, QX3 measure cancel first.
- 2026-11-20 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-20 `3-review-plan` — accept.
- 2026-11-20 12:35 kanban-flow: implement on local
- 2026-11-20 12:35 kanban-flow: STOPPED for the overseer: implement ended rc=1 (no report)
- 2026-11-20 overseer: start failed (herdr pane busy, agent_pane_busy), no work done; restarted.
- 2026-11-20 12:36 kanban-flow: implement on local
- 2026-11-20 13:39 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-20 13:43 overseer: functional accept — functional accept: table-tab sort/filter asks 'This may run long' (table, rows, reason; Run anyway / Cancel / Don't ask again for this table, session memory) when rows ≥ slow_rows (Preferences, default 1 000 000, 0 off) and no index leads the sort/filter column or the op is Like/<>/IS NOT NULL; facts read once per tab, fail open (no facts, facts late); live 14330: guard.dbo.big 2 000 000 rows, leads = id. 26 slow unit + 18 kittests green. → 6-done
