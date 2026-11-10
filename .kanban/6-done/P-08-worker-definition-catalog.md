---
id: P-08
title: Worker: answer Definition and LoadCatalog
type: build
complexity: standard
depends_on: [P-06, P-07]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As the editor and explorer, I want the DB thread to answer definition and catalog requests, so that scripting, go-to-definition, completion and quick search have their data.

## Scope

- `src/db/worker.rs`: the two arms
- `tests/live.rs`: live tests

## Out of scope

- caching (the app)

## Acceptance criteria

- [x] `Definition` → `Definition { request_id, text }` or `DefinitionFailed`; not connected → `DefinitionFailed("not connected")`
- [x] `LoadCatalog { database }` → `Catalog { database, objects }`; an error sends nothing but is not silent: it becomes `UseFailed { database, message }` (shown in the status line)
- [x] live: on `mssql_ui_live` (created as in N-09) the definition of `dbo.t` contains `CREATE TABLE [dbo].[t]` and `[id] INT NOT NULL`; a view `dbo.v` (created by the test) returns its `CREATE VIEW` text; the catalog contains `dbo.t` with columns `id`, `name` in order

## Artifacts

- brief (= plan): `.kanban/briefs/P-08.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/P-08-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's second feedback round (single-use read-only override, confirm before write per database, cancel, completion, quick search, cell viewer, export/copy, tabs and pinned results, execution plans, definitions, AI via a configured command).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 12:52 kanban-flow: implement on local
- 2026-11-10 13:02 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-10 14:50 overseer: functional held — live definition tests fail (8120 from P-07's query); fix in P-32
- 2026-11-10 16:42 overseer: functional accept — live definition tests pass with P-32 → 6-done
