---
id: Y-21
title: Hide schemas, favourite schemas, the rest out of the way
type: build
complexity: standard
depends_on: [Y-20]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user of databases with many schemas I do not care about, I want to hide schemas and star the ones I use, so that the tree shows what I work in first and the rest only on demand.

## Scope

- store migration 8 `schema_marks` + `Store::schema_marks` / `Store::set_schema_mark`
- `Link::schema_marks`, `TreeCtx::schema_marks`, `ExplorerAction::SetSchemaMark`
- schema context menu: Favorite schema / Remove favorite, Hide schema / Unhide schema
- database body order: ★ Favorites, favourite schemas, `Other schemas (n)` (only when a favourite schema exists), `Hidden (n)`

## Out of scope

- filtering in the catalog SQL
- profile export/import of marks
- Redis/ES trees
- hiding whole databases

## Acceptance criteria

- [x] store test: marks round-trip per (server_name, database, schema); setting `None` removes the row; a second mark replaces the first; another server_name sees none
- [x] store test: migration 8 on a v7 file keeps its rows and `user_version` becomes 8
- [x] kittest: `Hide schema` on a schema sends `SetSchemaMark { mark: Some(Hidden) }`; the app writes it and the schema moves under a collapsed `Hidden (1)` branch at the bottom of its database, without a new catalog request
- [x] kittest: under `Hidden (n)` a schema's menu offers `Unhide schema`, which sends `mark: None` and the schema is back in the list
- [x] kittest: with one favourite schema, it is listed first with the star, and every other visible schema is under a collapsed `Other schemas (n)` branch; with no favourite schema there is no such branch
- [x] kittest: a starred table in a hidden schema still shows under ★ Favorites
- [x] a store write that fails leaves the tree as it was and shows the error where favourites show theirs

## Artifacts

- brief (= plan): `.kanban/briefs/Y-21.md`
- design: `.kanban/architecture.md` (section "Tree look and schema marks")
- reports: `.kanban/reports/Y-21-*.md`

## Log

- 2026-11-16 `1-requirement` — owner request 2026-11-16: kind icons before the profile name; readable colour codes in the SQL tree; hide uninteresting schemas, favourite schemas, non-favourites out of the way.
- 2026-11-16 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-16 `3-review-plan` — accept: interface fixed in architecture.md, glyph map decided once for Y-19..Y-21.
- 2026-11-16 14:54 kanban-flow: implement on local
- 2026-11-16 15:11 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-16 15:11 overseer: functional accept — functional accept: schema_marks migration 8 + store API; schema menu Favorite/Remove, Hide/Unhide; order Favorites, favourite schemas starred, Other schemas (n) only with a favourite, Hidden (n) collapsed with weak names; client-side, no re-request; store errors to favorites_error. → 6-done
