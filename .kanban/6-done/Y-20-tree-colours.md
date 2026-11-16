---
id: Y-20
title: Glyph and colour per node kind in the SQL object tree
type: build
complexity: standard
depends_on: [Y-19]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user browsing a SQL Server, I want databases, schemas, tables, views, procedures and functions each marked with their own glyph and colour, so that the tree reads at a glance.

## Scope

- glyph + tone per node kind in `src/ui/explorer.rs` (map in architecture.md)
- `icons::FOLDER_SIMPLE`, `icons::TERMINAL`

## Out of scope

- Redis key tree and Elasticsearch index tree
- coloured names (only the glyph is coloured)
- column glyphs
- schema hide/favourite (Y-21)

## Acceptance criteria

- [x] kittest: a database row, a schema row, the four branch headers and a table, view, procedure and function row each start with the glyph of the map in architecture.md, drawn in the colour of that map
- [x] a starred table shows the star (accent) then the table glyph then the name
- [x] the name text keeps the normal text colour; the current database stays bold
- [x] row heights unchanged: the Y-16 virtualisation tests in conn_tree.rs and explorer.rs pass unedited
- [x] `icons::ALL` holds FOLDER_SIMPLE and TERMINAL (count 43)

## Artifacts

- brief (= plan): `.kanban/briefs/Y-20.md`
- design: `.kanban/architecture.md` (section "Tree look and schema marks")
- reports: `.kanban/reports/Y-20-*.md`

## Log

- 2026-11-16 `1-requirement` — owner request 2026-11-16: kind icons before the profile name; readable colour codes in the SQL tree; hide uninteresting schemas, favourite schemas, non-favourites out of the way.
- 2026-11-16 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-16 `3-review-plan` — accept: interface fixed in architecture.md, glyph map decided once for Y-19..Y-21.
- 2026-11-16 14:40 kanban-flow: implement on local
- 2026-11-16 14:54 kanban-flow: facets accept after 1 round(s) on local; merged; functional review: overseer
- 2026-11-16 15:11 overseer: functional accept — functional accept: one labelled() LayoutJob per node (star, kind glyph in Tone, name in text colour; current db strong), map as architecture.md; row heights unchanged; icons 43. → 6-done
