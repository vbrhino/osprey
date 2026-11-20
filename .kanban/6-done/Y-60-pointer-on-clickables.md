---
id: Y-60
title: A hand on everything that takes a click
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

As a user, I want the cursor to turn into a hand over anything I can click and never into a text cursor over a tree row, so that I can see what is clickable.

## Scope

- `visuals.interact_cursor = Some(PointingHand)` in `theme::apply_style`
- `theme::clickable(response)` applied to every click-sensing Label, `ui.interact` rect, pill and CollapsingState arrow listed in `~/Agent/ce/mssql-ui/audit-cursors.md`
- clickable tree rows (explorer, key, index, topic, connection, breadcrumb, history) are `.selectable(false)`
- `theme::icon_label` stays for toggling carets; a new `theme::glyph` (hover sense, hover text, accessibility name) replaces it where the click is ignored

## Out of scope

- grid cells and row numbers (arrow stays)
- any new hover fill

## Acceptance criteria

- [x] kittest: hovering the SQL grid column header, an explorer table row, a key-tree key, a collapse arrow and the health pill reports `CursorIcon::PointingHand` (`ctx.output(|o| o.cursor_icon)`)
- [x] kittest: hovering an explorer table row never reports `CursorIcon::Text`
- [x] kittest: hovering a grid cell and a decorative glyph (lock in the connection tree) reports `Default`; the column resize edge `ResizeColumn`
- [x] existing UAT and unit tests pass unedited

## Artifacts

- brief (= plan): `.kanban/briefs/Y-60.md`
- design: `.kanban/architecture.md` (section "Pointer and speed search")
- renders: https://claude.ai/artifact/6zagTYnHF4w8J5a5HwkWji
- reports: `.kanban/reports/Y-60-*.md`

## Log

- 2026-11-20 `1-requirement` — owner 2026-11-20 on the options page https://claude.ai/artifact/6zagTYnHF4w8J5a5HwkWji (4 explorer agents; notes `~/Agent/ce/mssql-ui/design-type-to-find.md`, `design-slow-query-guard.md`, `audit-cursors.md`): "Ik volg de aanraders" = cursor (always), T:A speed search, Q:A metadata slow guard, QX3 measure cancel first.
- 2026-11-20 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-20 `3-review-plan` — accept.
- 2026-11-20 08:47 kanban-flow: implement on local
- 2026-11-20 10:17 kanban-flow: STOPPED for the overseer: implement ended rc=3 (no report)
- 2026-11-20 overseer: implement timed out at 90 min (local); work committed on the branch, compiles, 2047 unit green; continue note in the brief, back to `4-implement`.
- 2026-11-20 10:36 kanban-flow: implement on local
- 2026-11-20 10:54 kanban-flow: facets accept after 1 round(s) on local; merged; functional review: overseer
- 2026-11-20 10:55 overseer: functional accept — functional accept: interact_cursor hand for buttons/header/chips; theme::clickable on 33 label/rect/pill/arrow sites; 19 tree rows selectable(false); theme::glyph for decorative lock/plug/kind/funnel glyphs, icon_label kept for carets; kittests: table row, database arrow, health pill, Redis key = hand; tree row never Text; header hand, cell Default, edge ResizeColumn; lock Default. 2047 unit green. → 6-done
