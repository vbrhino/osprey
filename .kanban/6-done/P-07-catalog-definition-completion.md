---
id: P-07
title: Catalog: object definitions and the completion catalog
type: build
complexity: standard
depends_on: [P-01]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As the editor and the explorer, I want the source of an object and one list of every object with its columns, so that go-to-definition, scripting, completion and quick search work from the server's own catalog.

## Scope

- `src/db/catalog.rs`: `CatalogObject`, `definition_query`, `catalog_query`, `definition`, `catalog`, tests

## Out of scope

- sending (P-04, P-08)
- caching (the UI)

## Acceptance criteria

- [x] `definition_query` for a view, procedure or function returns `OBJECT_DEFINITION(OBJECT_ID(@P1))` with `@P1` = `[db].[schema].[object]`
- [x] for a table it returns `CREATE TABLE [schema].[name] (` + one line per column (name, type as in the `Columns` detail, `NULL`/`NOT NULL`) + a `CONSTRAINT [pk] PRIMARY KEY (cols)` line when there is a primary key + `);` built in SQL (`STRING_AGG … WITHIN GROUP (ORDER BY column_id)`)
- [x] the kind is decided in SQL from `sys.objects.type` (`U` → table); an unknown object returns no row and `definition` fails with `not found: [s].[o]`
- [x] `catalog_query` returns one row per (object, column) for kinds `U V P PC FN IF TF FS FT`, ordered by schema, object, `column_id`; procedures have one row with NULL column
- [x] `catalog` folds the rows into `CatalogObject`s in that order
- [x] names reach the SQL only through `quote_ident` or parameters (test with `a]b'c;`)

## Artifacts

- brief (= plan): `.kanban/briefs/P-07.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/P-07-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's second feedback round (single-use read-only override, confirm before write per database, cancel, completion, quick search, cell viewer, export/copy, tabs and pinned results, execution plans, definitions, AI via a configured command).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 10:11 kanban-flow: implement on local
- 2026-11-10 10:31 kanban-flow: facets accept after 3 round(s) on local; merged; functional review: overseer
- 2026-11-10 14:50 overseer: functional held — live definition tests fail (8120); fix in P-32
- 2026-11-10 16:42 overseer: functional accept — definition query fixed by P-32; live definition tests pass → 6-done
