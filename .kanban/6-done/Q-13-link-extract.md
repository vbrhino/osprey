---
id: Q-13
title: Extract the per-connection state into Link
type: build
complexity: hard
depends_on: [Q-25]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As an implementer of the multi-connection cards, I want everything that belongs to one open connection in one struct, so that the app can hold several.

## Scope

- new `src/ui/link.rs` (`Link`, `Backend` with only `Sql` for now), `src/ui/mod.rs`
- `src/ui/app.rs` + `src/ui/app/**`: `App.link: Link` replaces the moved fields

## Out of scope

- several links (Q-15)
- Backend::Kv (Q-23)
- any behaviour change

## Acceptance criteria

- [x] `App` no longer has the fields `worker`, `session`, `explorer`, `favorites`, `confirm_writes`, `catalog`, `catalog_pending`, `override_on`, `cancelling`, `connected`; `App.link: Link` holds them (`connected` becomes `link.profile: Option<Profile>` for this card)
- [x] a move: no new behaviour, the same tests pass by name and count; test helpers reach the fields through `app.link`
- [x] `Link::events()` and `cancel_flag()` exist and the app reads the worker only through them or `link.backend`

## Artifacts

- brief (= plan): `.kanban/briefs/Q-13.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/Q-13-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's third feedback round (table click opens rows, sort, filter, nicer UI with pills, IntelliJ-style connections tree, Redis as a datasource).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 02:34 kanban-flow: implement on local
- 2026-11-11 02:44 kanban-flow: facets accept after 1 round(s) on local; merged; functional review: overseer
- 2026-11-11 03:42 overseer: functional accept — pure move, fields through app.link → 6-done
