---
id: Y-24
title: One object list per database, filter across all schemas
type: build
complexity: hard
depends_on: [Y-23]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user of a database with many schemas and thousands of tables, I want the tree to load all objects of a database at once and the filter to search all its schemas, so that I find a table without opening its branch first.

## Scope

- `Node::Contents { database }` and `children_query` for it: every table, view, procedure and function with schema, kind and row count, one query
- the explorer builds schemas, kinds and counts from that one answer; `Node::Schemas` and `Node::Objects` are no longer asked by the tree
- filter over the whole database; schemas with hits open with their count; hit highlighted
- no `Databases` header row under a profile; databases are the first level
- row count as weak text right of a table name (E2)

## Out of scope

- the kind level itself (Y-25)
- columns in the per-database load (stay lazy)
- Redis/ES trees

## Acceptance criteria

- [x] live test: `Node::Contents` on the test database returns every table, view, procedure and function of every schema with the right kind, and the row count of a table with 3 rows is 3; a view's count is empty
- [x] test: one database expand sends exactly one catalog command; opening schemas and kinds after that sends none
- [x] kittest: filter `pay` with tables `dbo.EmployeePayslip`, `pay.PayRun`, `hr.Absence` loaded: `dbo` and `pay` show with `(1)`, `hr` is not drawn, the hits are drawn with the match highlighted; clearing the filter restores the tree as it was
- [x] kittest: a profile's tree starts with its databases, no `Databases` row
- [x] kittest: a table row shows its row count as weak text at the right (`1.3M`, `48.2k`, `0`), a view none
- [x] Y-21 still holds: favourite schemas first, `Other schemas (n)`, `Hidden (n)`; a hit in a hidden schema shows under `Hidden (n)`
- [x] query text: one statement, metadata views only (`sys.objects`, `sys.schemas`, `sys.partitions` with `index_id < 2`), no `dm_` view, no `COUNT(*)` on a user table

## Artifacts

- brief (= plan): `.kanban/briefs/Y-24.md`
- design: `.kanban/architecture.md` (section "Object tree views")
- renders: https://claude.ai/artifact/4yBTFVL3HsyTzoZ9pgxFoX
- reports: `.kanban/reports/Y-24-*.md`

## Log

- 2026-11-16 `1-requirement` — owner 2026-11-16 after the tree review (3 reviewers, renders at claude.ai/artifact/4yBTFVL3HsyTzoZ9pgxFoX): "A en B beide bouwen, via personalisatie selecteerbaar: A = grouped view, B = filtered view; right click op een tabel -> 'View options -> ...', geldt voor de hele app. E1, E2 (als geen extra load op de database), E3."
- 2026-11-16 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-16 `3-review-plan` — accept.
- 2026-11-16 16:17 kanban-flow: implement on local
- 2026-11-16 16:54 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-16 17:57 overseer: functional accept — functional accept: one metadata query per database (sys.objects/schemas/partitions index_id<2), filter across schemas with counts and highlight, databases first level, weak row counts; live contents test green, 1645 unit green. No explicit test for a filter hit in a hidden schema; code routes it under Hidden (n). → 6-done
