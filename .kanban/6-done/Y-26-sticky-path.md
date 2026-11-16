---
id: Y-26
title: Sticky path at the top of the left panel
type: build
complexity: standard
depends_on: [Y-25]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user scrolling through a long list of tables, I want the database and schema I am in pinned at the top of the panel, so that I keep my bearings.

## Scope

- a one-row bar at the top of the left panel's scroll area: `glyph database › glyph schema` of the first row on screen, when its headers scrolled out of view
- clicking a part scrolls to that header

## Out of scope

- breadcrumbs for Redis/ES trees
- a path for the profile/folder level

## Acceptance criteria

- [x] kittest: a schema with 500 tables scrolled to row 200 shows `payroll › dbo` pinned at the top, in the Y-20 glyph colours; at the top of the list (headers visible) no bar is drawn
- [x] kittest: clicking `dbo` in the bar scrolls so the `dbo` row is the first row on screen
- [x] the bar is painted over the scroll area (no layout change): the Y-16 virtualisation and edge-hint tests pass unedited

## Artifacts

- brief (= plan): `.kanban/briefs/Y-26.md`
- design: `.kanban/architecture.md` (section "Object tree views")
- renders: https://claude.ai/artifact/4yBTFVL3HsyTzoZ9pgxFoX
- reports: `.kanban/reports/Y-26-*.md`

## Log

- 2026-11-16 `1-requirement` — owner 2026-11-16 after the tree review (3 reviewers, renders at claude.ai/artifact/4yBTFVL3HsyTzoZ9pgxFoX): "A en B beide bouwen, via personalisatie selecteerbaar: A = grouped view, B = filtered view; right click op een tabel -> 'View options -> ...', geldt voor de hele app. E1, E2 (als geen extra load op de database), E3."
- 2026-11-16 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-16 `3-review-plan` — accept.
- 2026-11-16 18:08 kanban-flow: implement on local
- 2026-11-16 18:33 kanban-flow: facets accept after 1 round(s) on local; merged; functional review: overseer
- 2026-11-16 19:51 overseer: functional accept — functional accept: sticky path painted over the scroll area for the rows on screen, glyph colours of Y-20, click scrolls to the header; Y-16 virtualisation tests unchanged. → 6-done
