---
id: Y-19
title: Kind icon before the profile name in the connection tree
type: build
complexity: mechanical
depends_on: []
reviews:
  architecture: pending
  code-guidelines: pending
  functional: pending
  test-coverage: pending
---

## Story

As a user with SQL Server, Redis and Elasticsearch profiles side by side, I want an icon per kind in front of each profile's name, so that I see at a glance what a profile connects to.

## Scope

- `icons::FILE_SQL`, `icons::STACK`, `icons::BINOCULARS` (in `ALL`)
- a kind glyph between the colour dot and the name of every profile row, hover = kind name

## Out of scope

- vendor logos
- icons in tabs, the profile form or the welcome page
- colours inside the trees (Y-20)

## Acceptance criteria

- [ ] kittest: a SQL Server, a Redis and an Elasticsearch profile each draw their own glyph (FILE_SQL, STACK, BINOCULARS) left of the name, right of the colour dot
- [ ] hovering the glyph shows `SQL Server` / `Redis` / `Elasticsearch` (`Kind::display`)
- [ ] the row height and the name label are unchanged: existing conn_tree tests stay green without edits to their row lookups
- [ ] `icons::ALL` holds the three new glyphs and the font test passes

## Artifacts

- brief (= plan): `.kanban/briefs/Y-19.md`
- design: `.kanban/architecture.md` (section "Tree look and schema marks")
- reports: `.kanban/reports/Y-19-*.md`

## Log

- 2026-11-16 `1-requirement` — owner request 2026-11-16: kind icons before the profile name; readable colour codes in the SQL tree; hide uninteresting schemas, favourite schemas, non-favourites out of the way.
- 2026-11-16 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-16 `3-review-plan` — accept: interface fixed in architecture.md, glyph map decided once for Y-19..Y-21.
- 2026-11-16 14:34 kanban-flow: implement on local
- 2026-11-16 14:40 kanban-flow: facets accept after 1 round(s) on local; merged; functional review: overseer
