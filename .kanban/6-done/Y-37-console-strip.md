---
id: Y-37
title: Generated tabs fold their console to one line
type: build
complexity: standard
depends_on: [Y-32]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user browsing a Redis key or an Elasticsearch index, I want the generated command folded to one line, so that the value gets the height and I still see what ran.

## Scope

- a tab whose source is `Key`, `Index` (and later `Topic`) draws a one-line strip instead of the editor: terminal glyph, the command or request line (first line, middle-elided), and `console` at the right
- clicking the strip (or `console`) unfolds the editor as today; the fold state is per tab and not stored
- typing in the unfolded editor turns the tab into a free console tab, as today; a free tab never folds
- SQL tabs (`Free`, `Table`) are unchanged

## Out of scope

- what the body below shows (later cards)
- history, AI, export

## Acceptance criteria

- [x] kittest: opening `shop:customer:1` shows one strip `HGETALL shop:customer:1` (or its successor command) and no multiline editor; the grid starts directly below it
- [x] kittest: clicking the strip shows the editor with the full text; typing a character turns the tab into a free tab whose editor stays open
- [x] kittest: an index tab shows `GET /shop-orders-2026/_search` in the strip; the search bar and filters stay visible
- [x] kittest: a table tab and a free SQL tab still show the editor

## Artifacts

- brief (= plan): `.kanban/briefs/Y-37.md`
- design: `.kanban/architecture.md` (section "Middle panel")
- renders: https://claude.ai/artifact/KuFBX2pwuprEaj9xB4C8rR
- reports: `.kanban/reports/Y-37-*.md`

## Log

- 2026-11-16 `1-requirement` — owner 2026-11-16 after the middle-panel options page (renders at claude.ai/artifact/KuFBX2pwuprEaj9xB4C8rR): "R:A S:B P:A + RX1 RX2 RX3 SX3 PX2".
- 2026-11-16 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-16 `3-review-plan` — accept.
- 2026-11-17 00:20 kanban-flow: implement on local
- 2026-11-17 00:48 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-17 01:00 overseer: functional accept — functional accept: key and index tabs fold the console to one middle-elided strip, click unfolds, typing turns it free and keeps it open, SQL tabs keep the editor, fold per tab; 1818 unit green. → 6-done
