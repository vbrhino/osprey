---
id: Y-22
title: Tab bar in three rows - folder, environment, tabs - with an environment band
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

As a user with tabs open on several clients and environments, I want the tab bar grouped as folder, then environment, then tabs, and the environment I work in shown unmistakably, so that I find my tab and never mistake production for test.

## Scope

- `Tabs::show_bar` draws three rows: folders, environments of the chosen folder, tabs of the chosen folder + environment
- an environment band: a full-width strip under the bar in the environment colour of the shown tab, with its label
- per (folder, environment) the last shown tab is remembered for the session

## Out of scope

- reordering tabs by drag
- saving the grouping or the remembered tab across restarts (tab order and binding are saved as now)
- changing the connection tree

## Acceptance criteria

- [x] kittest: tabs bound to profiles in folders `A` (Test, Production) and `B` (Test) plus one unbound tab: row 1 shows `A`, `B`, `No connection`; with a tab of `A`/Production shown, row 2 shows `Test` and `Production` pills of folder A, and row 3 shows only the tabs of A/Production
- [x] kittest: clicking folder `B` shows the last shown tab of B (else its first); clicking the `Test` pill of A shows the last shown tab of A/Test
- [x] kittest: the shown tab's environment colours the band under the bar (`environment_color`), and the band names it (e.g. `PRODUCTION · <profile name>`); an unbound tab shows no band and no environment row
- [x] each tab in row 3 starts with the kind glyph of its profile (Y-19 map), then the colour dot and title as now; close, rename, spinner and `+` work as before (existing tab tests pass unedited, or with only the row lookup adapted)
- [x] a profile without a folder groups under `(no folder)`, the name the connection tree uses
- [x] closing the last tab of an environment or folder removes that pill and shows the tab `Tabs::close` picks, as now

## Artifacts

- brief (= plan): `.kanban/briefs/Y-22.md`
- design: `.kanban/architecture.md` (section "Tab bar")
- reports: `.kanban/reports/Y-22-*.md`

## Log

- 2026-11-16 `1-requirement` — owner 2026-11-16: "elke connectie die we openen, maakt een tab ... iets meer tree-based ... iets duidelijkers om aan te geven op welke omgeving we bezig zijn. Misschien 3 lagen? <Folder> <Omgeving> <bestaande tabs>"
- 2026-11-16 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-16 `3-review-plan` — accept.
- 2026-11-16 15:11 kanban-flow: implement on local
- 2026-11-16 15:48 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-16 16:18 overseer: functional accept — functional accept: three rows (folders incl. No connection, environment pills in Environment::ALL order, tabs of folder+env with kind glyph), environment band PRODUCTION · profile, last shown tab per group by tab id; existing tab tests green. → 6-done
