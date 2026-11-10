---
id: P-06
title: Worker: estimated and actual execution plans
type: build
complexity: hard
depends_on: [P-05]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user tuning a query, I want its estimated plan without running it and its actual plan when I run it, so that I see where the cost goes.

## Scope

- `src/db/worker.rs`: `Explain`
- `tests/live.rs`: live tests

## Out of scope

- parsing and showing plans (P-19, P-20)

## Acceptance criteria

- [x] estimated (`actual: false`): `SET SHOWPLAN_XML ON` alone, then each batch, collecting the single XML cell of each result, then `SET SHOWPLAN_XML OFF` on every path (also after a failing batch); `Plan { xml }` then `QueryDone { total_rows: 0 }`
- [x] if `SET SHOWPLAN_XML ON` fails, nothing else is sent and the result is `QueryFailed`
- [x] estimated on a read-only connection: no gate (nothing executes), but inside the backstop transaction
- [x] actual (`actual: true`): gate and backstop as for `Execute`; `SET STATISTICS XML ON` before, `OFF` after on every path; result sets stream as usual except a set whose only column is `Microsoft SQL Server 2005 XML Showplan`, which is collected into `Plan` instead
- [x] the cancel flag works for `Explain` as for `Execute`
- [x] live: estimated plan of `SELECT * FROM sys.objects` is one XML containing `<ShowPlanXML`; actual plan of `SELECT TOP 5 name FROM sys.objects` returns 5 rows and one plan; after either, `SELECT 1` returns rows normally (showplan is off again)

## Artifacts

- brief (= plan): `.kanban/briefs/P-06.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/P-06-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's second feedback round (single-use read-only override, confirm before write per database, cancel, completion, quick search, cell viewer, export/copy, tabs and pinned results, execution plans, definitions, AI via a configured command).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 12:10 kanban-flow: implement on local
- 2026-11-10 12:52 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-10 14:50 overseer: functional held — Actual Explain returns no plan (2 live tests); fix in P-33
- 2026-11-10 19:29 overseer: functional accept — with P-33: Explain estimated and actual live tests pass → 6-done
