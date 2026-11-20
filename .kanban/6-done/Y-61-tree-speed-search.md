---
id: Y-61
title: Type in the tree to jump to an object
type: build
complexity: hard
depends_on: [Y-60]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user of a database with thousands of tables, I want to click in the tree and type `paa5` to land on `GBVPAA51`, highlighted, so that I find a table without scrolling or a filter box.

## Scope

- tree-active flag on the left panel (set by a click in it, cleared by a click outside), keys taken only while no TextEdit has focus
- `SpeedSearch { query, hits, at }`: hits from the scope link's loaded `Contents`, current database first, ranked by `palette::rank` with a final tiebreak on name
- the current hit revealed with `Explorer::reveal`, the matched span on `bracket_fill`; next / previous / Esc / Backspace as in the architecture
- overlay at the bottom of the panel: `query  n / m`, or the no-match line; a hint `type to find` in the tooltip of the object filter box

## Out of scope

- Redis, Elasticsearch, Pulsar trees
- fuzzy (subsequence) matching
- merging the connection filter or removing per-link boxes
- loading unexpanded databases

## Acceptance criteria

- [x] kittest: with `GBVPAA01`, `GBVPAA51`, `GBVPAA52` loaded, a click in the tree then typing `paa5` reveals and lights `GBVPAA51`, and its label highlights `PAA5`
- [x] kittest: Enter moves to `GBVPAA52`, Enter again wraps to `GBVPAA51`; Shift+Enter goes back; the overlay shows `1 / 2`
- [x] kittest: `dbo.paa` matches by `schema.name`; a hit in the current database comes before an equal hit in another loaded database
- [x] kittest: with the editor focused, typing does not start a search; after a click in the grid, typing does not either
- [x] kittest: Esc ends the search and the overlay; a query without hits shows the no-match line and lights nothing
- [x] perf: typing a character with 10 000 loaded objects costs one ranking (counter), not one per frame; frame p95 within the tree budget

## Artifacts

- brief (= plan): `.kanban/briefs/Y-61.md`
- design: `.kanban/architecture.md` (section "Pointer and speed search")
- renders: https://claude.ai/artifact/6zagTYnHF4w8J5a5HwkWji
- reports: `.kanban/reports/Y-61-*.md`

## Log

- 2026-11-20 `1-requirement` — owner 2026-11-20 on the options page https://claude.ai/artifact/6zagTYnHF4w8J5a5HwkWji (4 explorer agents; notes `~/Agent/ce/mssql-ui/design-type-to-find.md`, `design-slow-query-guard.md`, `audit-cursors.md`): "Ik volg de aanraders" = cursor (always), T:A speed search, Q:A metadata slow guard, QX3 measure cancel first.
- 2026-11-20 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-20 `3-review-plan` — accept.
- 2026-11-20 10:54 kanban-flow: implement on local
- 2026-11-20 12:35 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-20 12:36 overseer: functional accept — functional accept: click in the left panel then type → hits of the last-clicked link (else the tab's), current database first, palette::rank with name tiebreak, dot names the schema; reveal lights the hit and marks the letters; Enter/F3/Down next, Shift+Enter/Shift+F3/Up previous, wraps; overlay 'q  n / m' or the no-match line; Esc/empty ends; editor, grid and panel text boxes keep their keys; one ranking per keystroke; 'type to find' hint on the object filter box. 46 targeted tests green. → 6-done
