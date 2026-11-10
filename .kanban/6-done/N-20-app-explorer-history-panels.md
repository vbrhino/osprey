---
id: N-20
title: App: explorer and history panels
type: build
complexity: hard
depends_on: [N-19, N-09, N-14, N-16, N-18]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want the object tree on the left and my query log on the right of the editor, wired to the server and the store, so that I browse, star, load and re-run without typing.

## Scope

- `src/ui/app.rs`: explorer and history panels, event routing, actions, tests

## Out of scope

- new features beyond the two panels

## Acceptance criteria

- [x] events go to `explorer.apply` first; only events it does not consume reach the session
- [x] on `Connected`: `explorer.reset()` and the `Databases` request is sent; on `Disconnected`: `reset()`
- [x] on `ContextChanged`: the history panel reloads for the new key with its filter (limit 500), and favorites reload with `favorite_tables(server_name)`
- [x] explorer actions: `Send(cmd)` → worker; `InsertSql(sql)` → `editor.set_text`; `ToggleFavorite` → `set_favorite_table` for `DbKey { server_name, database }` then favorites reload
- [x] history actions: `Load` → editor; `Run` → editor + run; `SetFavorite`/`Delete` → store, then reload; `FilterChanged` → reload
- [x] a `UseFailed` shows in the status line in red
- [x] left `SidePanel` (resizable, default 260 px) explorer, right `SidePanel` (resizable, default 320 px) history, both only while connected

## Artifacts

- brief (= plan): `.kanban/briefs/N-20.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/N-20-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's feedback on the first build (Ctrl+Enter, saved connections with keychain secrets and app-enforced read-only, object explorer with favorite tables, per-database query history with favorites).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 09:53 kanban-flow: implement on local
- 2026-11-10 10:08 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-10 10:09 overseer: functional accept — gating reviews accepted; build HEAD verify green (247 tests), live 22/22 → 6-done
