---
id: N-14
title: Store: favorite tables per database
type: build
complexity: mechanical
depends_on: [N-10, N-03]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want to star tables per database, so that the ones I use show up first in the explorer.

## Scope

- `src/store/favorites.rs`: `TableRef`, the two `Store` methods, tests

## Out of scope

- UI (N-16)

## Acceptance criteria

- [x] `set_favorite_table(key, t, true)` twice keeps one row; `false` removes it; removing a missing one is Ok
- [x] `favorite_tables(server)` groups by database, each list sorted by schema then name, and never returns another server's favorites

## Artifacts

- brief (= plan): `.kanban/briefs/N-14.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/N-14-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's feedback on the first build (Ctrl+Enter, saved connections with keychain secrets and app-enforced read-only, object explorer with favorite tables, per-database query history with favorites).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 08:58 kanban-flow: implement on local
- 2026-11-10 09:05 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-10 09:18 overseer: functional accept — gating reviews accepted; verify green; live suite 22/22 on 127.0.0.1:14330 → 6-done
