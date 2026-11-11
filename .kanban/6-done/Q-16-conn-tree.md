---
id: Q-16
title: Connections tree: folders, profiles, open connections
type: build
complexity: standard
depends_on: [Q-05, Q-13]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want my saved connections as the root of the side tree, with each open connection's databases below it, like IntelliJ's Database panel.

## Scope

- new `src/ui/conn_tree.rs`, `src/ui/mod.rs` declaration

## Out of scope

- using it in the app (Q-17)
- Redis key tree (Q-22)

## Acceptance criteria

- [x] folders (collapsible) → profiles: colour dot (`profile_color`), name, environment pill, LOCK icon when read-only, PLUGS_CONNECTED when open
- [x] expanding a closed profile returns `Connect(id)`; an open profile shows `link.explorer.show(..)` below it and wraps each `ExplorerAction` in `TreeAction::Explorer { profile_id, action }`
- [x] profile context menu: New query, Connect/Disconnect, Edit, Duplicate, Delete; folder menu: New connection here; the panel has a filter box (matches profile names) and a `New connection` button
- [x] double-click on a profile returns `NewQuery(id)` (connecting first is the app's job)
- [x] the grouping (folders sorted, profiles by environment then name, filter) is a pure fn, tested

## Artifacts

- brief (= plan): `.kanban/briefs/Q-16.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/Q-16-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's third feedback round (table click opens rows, sort, filter, nicer UI with pills, IntelliJ-style connections tree, Redis as a datasource).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 02:45 kanban-flow: implement on local
- 2026-11-11 03:36 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-11 03:42 overseer: functional accept — grouping pure+tested, connect/new-query/menus, explorer actions wrapped with profile id → 6-done
