---
id: Y-25
title: View options: grouped view (kind chips) and filtered view (per-schema chips)
type: build
complexity: hard
depends_on: [Y-24]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want to choose app-wide how the object tree shows kinds — a grouped view with one row of kind chips, or a filtered view with chips per schema — so that the kind level no longer costs a row per kind per schema.

## Scope

- app setting `tree_view` = `grouped` | `filtered` in `app_settings`, default `grouped`
- context menu `View options` ▸ `Grouped view` / `Filtered view` (radio) on table, view, schema and database rows; the choice applies to every tree in the app and is saved
- grouped view (render A): chips `Tables n · Views n · Procs n · Fn n` under the filter box; a schema opens straight into one list of the lit kinds, kind glyph per row
- filtered view (render B): chips with counts on each schema row; an open schema lists the kinds lit on that row

## Out of scope

- the old kind branch rows as a third view
- saving per-schema chip state across restarts
- sticky path (Y-26), recents (Y-27)

## Acceptance criteria

- [x] store test: `tree_view` round-trips; an unknown or missing value reads `grouped`
- [x] kittest: right-click on a table → `View options` ▸ `Filtered view` saves `filtered`, and a second connection's tree also draws per-schema chips in the same frame series
- [x] kittest grouped: chips default Tables + Views lit, with the database totals; an open schema `dbo` lists its tables then views (each kind by name), each row with its kind glyph; toggling `Procs` on adds the procedures; no `Tables`/`Views` header rows are drawn
- [x] kittest filtered: each schema row carries chips only for kinds it holds, with counts; on open only Tables is lit; clicking the `Views` chip of `dbo` shows its views and not those of `hr`
- [x] kittest: with a filter typed, both views show only hits; a kind chip with no hits is drawn weak
- [x] procedures and functions keep their context menu (Script definition, Script as) and tables/views keep theirs (incl. New query, star)
- [x] rows keep fixed heights: a long schema list scrolls and stays virtualised (Y-16 tests unedited)

## Artifacts

- brief (= plan): `.kanban/briefs/Y-25.md`
- design: `.kanban/architecture.md` (section "Object tree views")
- renders: https://claude.ai/artifact/4yBTFVL3HsyTzoZ9pgxFoX
- reports: `.kanban/reports/Y-25-*.md`

## Log

- 2026-11-16 `1-requirement` — owner 2026-11-16 after the tree review (3 reviewers, renders at claude.ai/artifact/4yBTFVL3HsyTzoZ9pgxFoX): "A en B beide bouwen, via personalisatie selecteerbaar: A = grouped view, B = filtered view; right click op een tabel -> 'View options -> ...', geldt voor de hele app. E1, E2 (als geen extra load op de database), E3."
- 2026-11-16 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-16 `3-review-plan` — accept.
- 2026-11-16 16:54 kanban-flow: implement on local
- 2026-11-16 17:54 kanban-flow: STOPPED for the overseer: implement ended rc=3 (no report)
- 2026-11-16 overseer: round 1 timed out at 60 min with 2 commits, build green; resumed in the same worktree with a continue note in the brief.
- 2026-11-16 17:55 kanban-flow: implement on local
- 2026-11-16 18:08 kanban-flow: facets accept after 1 round(s) on local; merged; functional review: overseer
- 2026-11-16 19:51 overseer: functional accept — functional accept: TreeView grouped/filtered in app_settings (unknown reads grouped), View options in every tree menu switches all trees, chips with counts per database or per schema, filter leaves hits and draws empty chips weak, script menus kept, fixed row heights; 1682 unit green. → 6-done
