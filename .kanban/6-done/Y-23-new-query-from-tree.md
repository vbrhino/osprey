---
id: Y-23
title: New query from a database, schema or table in the tree
type: build
complexity: mechanical
depends_on: [Y-21]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user browsing a SQL Server, I want "New query" on the context menu of a database, schema, table or view, so that I can write my own query at any moment in a fresh tab that already runs on that connection and database.

## Scope

- context menu entry `New query` on database, schema, table and view rows of the SQL object tree (also under ★ Favorites, Other schemas, Hidden)
- `ExplorerAction::NewQuery { database, schema, table }`; the app opens a new tab bound to that profile, switches the connection to that database, titles and prefills the tab

## Out of scope

- a separate connection per tab
- running the query
- Redis and Elasticsearch trees (their profile row already offers `New query`)

## Acceptance criteria

- [x] kittest: right-click on a table `dbo.orders` in database `sales` → `New query` sends `NewQuery { database: "sales", schema: Some("dbo"), table: Some("orders") }`; on a schema `dbo` → `schema: Some("dbo"), table: None`; on a database → both `None`
- [x] app test: `NewQuery` for a table adds a NEW tab (the shown tab's text is untouched), bound to the profile, shown, titled `orders`, with text `SELECT TOP (1000) *\nFROM [dbo].[orders];\n` and the cursor at the end; for a schema titled `sales.dbo` with empty text; for a database titled `sales` with empty text
- [x] app test: when the connection's current database is not `sales`, exactly one `Command::UseDatabase("sales")` goes to that connection; when it already is `sales`, none
- [x] app test: a `NewQuery` on a read-only profile opens the tab as well (the run gate still refuses writes at run time)

## Artifacts

- brief (= plan): `.kanban/briefs/Y-23.md`
- reports: `.kanban/reports/Y-23-*.md`

## Log

- 2026-11-16 `1-requirement` — owner 2026-11-16: "ik wil ten alle tijden een 'eigen query' kunnen uitvoeren -> right click op een schema of tabel moet een query window openen, specifiek voor die connectie/schema/tabel."
- 2026-11-16 `2-plan` — brief written by the overseer (plan = brief). Database context is per connection (one connection per profile), so the tab switches the connection with `UseDatabase`, as the existing `Use database` menu does.
- 2026-11-16 `3-review-plan` — accept.
- 2026-11-16 15:48 kanban-flow: implement on local
- 2026-11-16 15:56 kanban-flow: facets accept after 1 round(s) on local; merged; functional review: overseer
- 2026-11-16 16:18 overseer: functional accept — functional accept: New query first in database/schema/table menus; new tab bound to the profile, UseDatabase only when the context differs, table prefilled SELECT TOP (1000), titles per card. → 6-done
