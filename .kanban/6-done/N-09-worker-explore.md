---
id: N-09
title: Worker: answer Explore with catalog children
type: build
complexity: standard
depends_on: [N-08, N-06]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As the explorer, I want the DB thread to answer a node request with its children, so that the tree loads level by level without blocking the UI.

## Scope

- `src/db/worker.rs`: the `Explore` arm
- `tests/live.rs`: live tests

## Out of scope

- caching (the UI does)
- the read-only gate (catalog queries bypass it)

## Acceptance criteria

- [x] `Explore { request_id, node }` → `Explored { request_id, node, items }` from `catalog::children`; an error → `ExploreFailed` with the message; not connected → `ExploreFailed` with `not connected` (unit test)
- [x] live: `Databases` contains `master`; a database `mssql_ui_live` with table `dbo.t (id int not null, name nvarchar(50) null)`, created by the test on a non-read-only connection if missing, shows schema `dbo`, table `t`, and columns `id`/`int not null`, `name`/`nvarchar(50) null` in that order
- [x] an `Explore` does not change the context (no `ContextChanged` after it)

## Artifacts

- brief (= plan): `.kanban/briefs/N-09.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/N-09-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's feedback on the first build (Ctrl+Enter, saved connections with keychain secrets and app-enforced read-only, object explorer with favorite tables, per-database query history with favorites).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 08:49 kanban-flow: implement on local
- 2026-11-10 08:57 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-10 09:18 overseer: functional accept — gating reviews accepted; verify green; live suite 22/22 on 127.0.0.1:14330 → 6-done
