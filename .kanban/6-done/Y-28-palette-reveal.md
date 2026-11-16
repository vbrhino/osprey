---
id: Y-28
title: Ctrl+P: show the object in the tree; one kind glyph map
type: build
complexity: standard
depends_on: [Y-27]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user who finds a table with Ctrl+P, I want Alt+Enter to show it in the tree, so that I see where it lives and what sits next to it.

## Scope

- Alt+Enter in the palette opens database → schema in the tree (and lights the kind chip it needs), scrolls the row into view and highlights it for 2 s
- the palette draws kind glyphs and tones from the explorer's map (Y-20), not its own

## Out of scope

- arrow-key navigation inside the tree

## Acceptance criteria

- [x] kittest: palette on `pay.PayRun`, Alt+Enter → the palette closes, database and `pay` are open, the `PayRun` row is on screen and highlighted; in filtered view the `Tables` chip of `pay` is lit
- [x] test: palette rows for a table, view, procedure and function draw the same glyph and colour as the tree
- [x] the palette's hint line names Alt+Enter

## Artifacts

- brief (= plan): `.kanban/briefs/Y-28.md`
- design: `.kanban/architecture.md` (section "Object tree views")
- renders: https://claude.ai/artifact/4yBTFVL3HsyTzoZ9pgxFoX
- reports: `.kanban/reports/Y-28-*.md`

## Log

- 2026-11-16 `1-requirement` — owner 2026-11-16 after the tree review (3 reviewers, renders at claude.ai/artifact/4yBTFVL3HsyTzoZ9pgxFoX): "A en B beide bouwen, via personalisatie selecteerbaar: A = grouped view, B = filtered view; right click op een tabel -> 'View options -> ...', geldt voor de hele app. E1, E2 (als geen extra load op de database), E3."
- 2026-11-16 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-16 `3-review-plan` — accept.
- 2026-11-16 18:56 kanban-flow: implement on local
- 2026-11-16 19:26 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-16 19:51 overseer: functional accept — functional accept: Alt+Enter in the palette reveals, opens, scrolls and lights the row (and the kind chip in both views), shared glyph map, hint names Alt+Enter. Overseer fixed red-after-merge: the reveal app test required full light on a wall-clock fade; now accepts half to full strength (a81c482). → 6-done
