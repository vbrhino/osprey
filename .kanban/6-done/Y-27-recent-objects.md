---
id: Y-27
title: Recent tables per database
type: build
complexity: standard
depends_on: [Y-26]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user who works in the same handful of tables every day, I want a `Recent` branch per database with the tables I opened last, so that I reach them in one click.

## Scope

- store migration 9 `recent_objects`; `Store::recent_objects` / `Store::touch_object`
- a table or view opened (rows, New query, Script as, palette Enter) is touched
- branch `Recent` above `★ Favorites` in each database: the 10 most recent, with their age (`today`, `yesterday`, `3 d`)

## Out of scope

- recents for procedures/functions
- syncing across machines
- clearing recents (a later card if asked)

## Acceptance criteria

- [x] store test: touching `dbo.Contract` twice keeps one row with count 2 and the later time; the list is newest first, capped at the limit asked; another server sees none
- [x] store test: migration 9 on a v8 file keeps its rows; `user_version` 9
- [x] app test: opening a table tab, a New query on a table and a palette Enter on a table each touch it once
- [x] kittest: `Recent` shows above `★ Favorites` with the newest first and its age; clicking one opens its rows like a tree click; no `Recent` row when the list is empty
- [x] a store write that fails does not stop the table from opening (said where favourites say theirs)

## Artifacts

- brief (= plan): `.kanban/briefs/Y-27.md`
- design: `.kanban/architecture.md` (section "Object tree views")
- renders: https://claude.ai/artifact/4yBTFVL3HsyTzoZ9pgxFoX
- reports: `.kanban/reports/Y-27-*.md`

## Log

- 2026-11-16 `1-requirement` — owner 2026-11-16 after the tree review (3 reviewers, renders at claude.ai/artifact/4yBTFVL3HsyTzoZ9pgxFoX): "A en B beide bouwen, via personalisatie selecteerbaar: A = grouped view, B = filtered view; right click op een tabel -> 'View options -> ...', geldt voor de hele app. E1, E2 (als geen extra load op de database), E3."
- 2026-11-16 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-16 `3-review-plan` — accept.
- 2026-11-16 18:33 kanban-flow: implement on local
- 2026-11-16 18:56 kanban-flow: facets accept after 3 round(s) on local; merged; functional review: overseer
- 2026-11-16 19:51 overseer: functional accept — functional accept: migration 9 recent_objects, touch once per open (tree, New query, palette), Recent above Favorites newest first with age, none when empty, refused write still opens and says so. → 6-done
