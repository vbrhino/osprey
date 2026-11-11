---
id: R-28
title: Icon-only labels have names
type: build
complexity: mechanical
depends_on: []
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a screen-reader user and as a UI test, I want the lock, plug and caret glyphs announced by meaning, so that no node is named by a private-use character alone.

## Scope

- `src/ui/conn_tree.rs`, `src/ui/index_tree.rs`, `src/ui/key_tree.rs`, `src/ui/explorer.rs`: glyph-only labels

## Out of scope

- visual change

## Acceptance criteria

- [x] a helper `ui::theme::icon_label(ui, icon, name)` shows the glyph with accessible name and hover text `name` (`Read only`, `Connected`, `Expand`/`Collapse` or what the glyph means)
- [x] a kittest test walks the AccessKit tree of an app with an open profile tree and finds no node whose label is only private-use characters (U+E000–U+F8FF), buttons or labels
- [x] row labels that start with an icon keep their text (`\u{e476} shop-orders-2026` may stay; only glyph-only nodes change)

## Artifacts

- brief (= plan): `.kanban/briefs/R-28.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/R-28-*.md`

## Log

- 2026-11-11 `1-requirement` — found in the overseer's Elasticsearch UAT run (2026-11-11).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 15:31 kanban-flow: implement on sonnet
- 2026-11-11 15:39 kanban-flow: facets accept after 2 round(s) on sonnet; merged; functional review: overseer
- 2026-11-11 15:46 overseer: functional accept — glyph-only labels named; UAT walks clean → 6-done
