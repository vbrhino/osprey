---
id: Y-44
title: Elasticsearch hits: readable nested fields, meta columns only when they matter
type: build
complexity: standard
depends_on: [Y-43]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user browsing an index, I want nested fields summarised and the meta columns hidden when they say nothing, so that the grid shows the document fields.

## Scope

- an array of objects shows as `2 lines` (the field's last path segment, singular/plural by count) in weak text; an object as `{3 fields}`; arrays of scalars as `a, b, c` cut at 60 chars
- `_index` shown only when the hits come from more than one index; `_score` only when the query has a scoring clause (search box text or a `match`); `_id` stays, weak, at the far right
- dates of a `date` field shown as `YYYY-MM-DD HH:MM` (UTC suffix `Z` dropped, tooltip the raw value)

## Out of scope

- the document pane (Y-45)

## Acceptance criteria

- [x] live: `shop-orders-2026` match_all shows no `_index`/`_score`, `lines` as `2 lines` style text, `_id` last
- [x] live: searching `paid` shows `_score`; searching `shop-orders*` (an alias over one index) still hides `_index`
- [x] test: export and copy keep the raw JSON of `lines` (display only)

## Artifacts

- brief (= plan): `.kanban/briefs/Y-44.md`
- design: `.kanban/architecture.md` (section "Middle panel")
- renders: https://claude.ai/artifact/KuFBX2pwuprEaj9xB4C8rR
- reports: `.kanban/reports/Y-44-*.md`

## Log

- 2026-11-16 `1-requirement` — owner 2026-11-16 after the middle-panel options page (renders at claude.ai/artifact/KuFBX2pwuprEaj9xB4C8rR): "R:A S:B P:A + RX1 RX2 RX3 SX3 PX2".
- 2026-11-16 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-16 `3-review-plan` — accept.
- 2026-11-17 12:40 kanban-flow: implement on local
- 2026-11-17 13:24 kanban-flow: facets accept after 3 round(s) on local; merged; functional review: overseer
- 2026-11-17 13:40 overseer: functional accept — functional accept: nested arrays as 'N lines', objects as {N fields}, scalar arrays cut at 60, _index only across indexes, _score only with a scoring query clause, _id weak last, dates without seconds/zone; export/copy raw; non-index grids keep JSON; live ES 22 green, 1963 unit green. → 6-done
