---
id: Q-04
title: Store schema v3: profile kind and colour, tab profile
type: build
complexity: standard
depends_on: []
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want profiles to carry a kind and a colour and tabs to remember their connection, so that Redis profiles, coloured pills and bound tabs survive a restart.

## Scope

- `src/store/db.rs`: migration 3
- `src/store/profiles.rs`: `Kind`, `Profile.kind`, `Profile.color`
- `src/store/tabs.rs`: `SavedTab.profile_id`
- elsewhere only the compile fix the signature change forces (callers, struct literals, test helpers)

## Out of scope

- UI for kind and colour (Q-05)
- using `profile_id` (Q-14)

## Acceptance criteria

- [x] migration 3 adds `profiles.kind TEXT NOT NULL DEFAULT 'mssql'`, `profiles.color TEXT`, `tabs.profile_id INTEGER` and sets `user_version = 3`
- [x] a version-2 store with a profile and a saved tab opens, migrates to 3, keeps both; the profile reads back `Kind::Mssql`, `color: None`; the tab `profile_id: None`
- [x] `save_profile` / `profiles` round-trip `kind` and `color` (`#rrggbb` lower-case in the column); an unreadable colour text reads back as `None`; an unknown kind text makes `profiles()` return a `StoreError`
- [x] `save_tabs` / `tabs` round-trip `profile_id`

## Artifacts

- brief (= plan): `.kanban/briefs/Q-04.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/Q-04-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's third feedback round (table click opens rows, sort, filter, nicer UI with pills, IntelliJ-style connections tree, Redis as a datasource).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 22:13 kanban-flow: implement on local
- 2026-11-10 22:40 kanban-flow: facets accept after 1 round(s) on local; merged; functional review: overseer
- 2026-11-11 03:42 overseer: functional accept — v2→v3 migration keeps data; kind/colour/profile_id round-trip → 6-done
