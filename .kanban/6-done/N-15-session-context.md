---
id: N-15
title: Session: follow the current database
type: build
complexity: mechanical
depends_on: [N-07]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As the app, I want the session to know the database queries run in, so that history and favorites use the right key.

## Scope

- `src/ui/session.rs`: `context` field, `ContextChanged`/`Disconnected` handling, tests

## Out of scope

- routing explorer events (the app does)

## Acceptance criteria

- [x] `ContextChanged(key)` sets `context`
- [x] `Disconnected` clears `context`; `Connected` leaves it (the worker sends `ContextChanged` right after)
- [x] `Explored`, `ExploreFailed`, `UseFailed` change nothing in the session

## Artifacts

- brief (= plan): `.kanban/briefs/N-15.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/N-15-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's feedback on the first build (Ctrl+Enter, saved connections with keychain secrets and app-enforced read-only, object explorer with favorite tables, per-database query history with favorites).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 09:01 kanban-flow: implement on local
- 2026-11-10 09:04 kanban-flow: facets accept after 1 round(s) on local; merged; functional review: overseer
- 2026-11-10 09:18 overseer: functional accept — gating reviews accepted; verify green; live suite 22/22 on 127.0.0.1:14330 → 6-done
