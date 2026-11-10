---
id: N-06
title: Catalog queries for the object explorer
type: build
complexity: standard
depends_on: [N-01]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As the explorer, I want one query per tree level (databases, schemas, objects, columns) with names passed as parameters, so that the tree loads lazily and an odd database or schema name can never break or inject into the query.

## Scope

- `src/db/catalog.rs`: `ObjectKind`, `Node`, `Item`, `quote_ident`, `children_query`, `children`, tests

## Out of scope

- sending or caching (protocol / worker / UI cards)
- indexes, triggers, keys (later)

## Acceptance criteria

- [x] `quote_ident("a]b")` is `[a]]b]`
- [x] `Databases` lists `sys.databases` the login can access (`HAS_DBACCESS(name) = 1`), detail = `state_desc`, by name
- [x] `Schemas { database }` lists schemas of that database holding at least one table, view, procedure or function, by name; the database name appears only via `quote_ident`
- [x] `Objects` lists one kind (`U`; `V`; `P`,`PC`; `FN`,`IF`,`TF`,`FS`,`FT`) of one schema, by name; the schema name is parameter `@P1`
- [x] `Columns` lists columns in `column_id` order; detail like `nvarchar(50) null`, `varchar(max) not null`, `decimal(18,2) null`, `int not null`; the object is located by `OBJECT_ID(@P1)` with `@P1` = `[db].[schema].[object]` built with `quote_ident`
- [x] no name ever appears in the SQL text except through `quote_ident` (test with a name containing `]`, `'` and `;`)
- [x] `children` runs the query with its parameters via `Client::query` and maps NULL detail to `""`; an error becomes its message

## Artifacts

- brief (= plan): `.kanban/briefs/N-06.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/N-06-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's feedback on the first build (Ctrl+Enter, saved connections with keychain secrets and app-enforced read-only, object explorer with favorite tables, per-database query history with favorites).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 08:09 kanban-flow: implement on local
- 2026-11-10 08:22 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-10 09:18 overseer: functional accept — gating reviews accepted; verify green; live suite 22/22 on 127.0.0.1:14330 → 6-done
