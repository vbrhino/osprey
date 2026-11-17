---
id: Y-45
title: Elasticsearch document pane
type: build
complexity: standard
depends_on: [Y-44]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user browsing an index, I want the selected hit shown as a whole document beside the grid, with nested arrays as small tables, so that I read an order without scrolling sideways.

## Scope

- right of the hits grid, the pane of Y-40 (same fold and width): title `_id`; the top-level fields as a key/value list in mapping order; a nested array as a subtable (columns = its object keys); an object as a collapsible group; scalars through `value_view`
- the pane follows the selected row; arrow keys move it
- `Copy as JSON` copies the `_source`

## Out of scope

- Discover-style field list (S:A not chosen)
- histogram, top values

## Acceptance criteria

- [x] kittest: selecting the first hit of a seeded result shows `created`, `customer_id`, `status`, `total` and a `lines` subtable with columns `sku qty`
- [x] kittest: Down moves the pane to the next hit
- [x] test: `Copy as JSON` gives exactly the `_source` object

## Artifacts

- brief (= plan): `.kanban/briefs/Y-45.md`
- design: `.kanban/architecture.md` (section "Middle panel")
- renders: https://claude.ai/artifact/KuFBX2pwuprEaj9xB4C8rR
- reports: `.kanban/reports/Y-45-*.md`

## Log

- 2026-11-16 `1-requirement` — owner 2026-11-16 after the middle-panel options page (renders at claude.ai/artifact/KuFBX2pwuprEaj9xB4C8rR): "R:A S:B P:A + RX1 RX2 RX3 SX3 PX2".
- 2026-11-16 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-16 `3-review-plan` — accept.
- 2026-11-17 13:24 kanban-flow: implement on local
- 2026-11-17 13:48 kanban-flow: facets accept after 1 round(s) on local; merged; functional review: overseer
- 2026-11-17 14:01 overseer: functional accept — functional accept: document pane beside ES hits (fields in mapping order, nested arrays as subtables, scalars via value_view), follows arrow keys, Copy as JSON gives the _source; live ES 23 green, 1971 unit green. → 6-done
