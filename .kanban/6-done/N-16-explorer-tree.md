---
id: N-16
title: Explorer: lazy object tree with favorites
type: build
complexity: hard
depends_on: [N-07, N-14]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want a tree of databases, schemas, tables, views, procedures, functions and columns that loads as I expand it, with my starred tables on top of each database, so that I discover a schema like in any DB manager.

## Scope

- `src/ui/explorer.rs`: `ExplorerAction`, `Explorer`, `select_top_sql`, tests

## Out of scope

- sending commands (the app does)
- search across the whole catalog (deferred)
- DDL scripting (deferred)

## Acceptance criteria

- [x] `request(node)` returns `Some(Command::Explore { request_id, node })` with a new id for a node neither loaded nor loading, `None` otherwise
- [x] `apply` stores the items of an `Explored` whose `request_id` is the one pending for that node and returns true; a stale or unknown id returns false and changes nothing
- [x] `ExploreFailed` marks the node failed (shown in red, retried by collapsing and expanding again: `request` allows a failed node)
- [x] `reset` forgets every node and pending request
- [x] tree: databases → `★ Favorites` (when the database has any) + schemas → `Tables`/`Views`/`Procedures`/`Functions` → objects → columns (tables and views only), each level requested on first expand
- [x] the current database is drawn bold; a database's context menu has `Use database` (→ `Send(Command::UseDatabase)`)
- [x] a table or view row: double-click → `InsertSql(select_top_sql(..))`; context menu `Select top 1000`, `Copy name` (`[schema].[name]` to the clipboard), `★ Favorite`/`Remove favorite` (→ `ToggleFavorite`)
- [x] a filter box above the tree hides loaded objects whose name does not contain the filter (case-insensitive)
- [x] `select_top_sql` quotes every part with `quote_ident`

## Artifacts

- brief (= plan): `.kanban/briefs/N-16.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/N-16-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's feedback on the first build (Ctrl+Enter, saved connections with keychain secrets and app-enforced read-only, object explorer with favorite tables, per-database query history with favorites).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 09:05 kanban-flow: implement on local
- 2026-11-10 09:28 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-10 10:09 overseer: functional accept — gating reviews accepted; build HEAD verify green (247 tests), live 22/22 → 6-done
