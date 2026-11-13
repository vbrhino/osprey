---
id: Y-07
title: Long names: middle elision, hover, fit column
type: build
complexity: standard
depends_on: [Y-06]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user with long ES index names, I want to see the part that differs, so that I can tell indices apart.

## Scope

- elide_middle helper
- used in index tree names and grid cells
- hover shows the full text
- double-click the header edge fits the column

## Out of scope

- grouping indices by prefix

## Acceptance criteria

- [x] test: elide_middle keeps the text when it fits, else head…tail within the width with tail >= head, never splits a char (multibyte input)
- [x] test: elide_middle with a width below the ellipsis returns just the ellipsis
- [x] kittest: two index names that share 35 characters show different text in a 200 px wide tree
- [x] kittest: double-clicking the header edge widens a column to fit its longest sampled value

## Artifacts

- brief (= plan): `.kanban/briefs/Y-07.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/Y-07-*.md`

## Log

- 2026-11-13 `1-requirement` — owner feedback 2026-11-13 (WSL): Ctrl+A closes the app; clipped headers; long index names; row select/copy; ES hits without visible match.
- 2026-11-13 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-13 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-13 11:59 kanban-flow: implement on sonnet
- 2026-11-13 12:07 kanban-flow: facets accept after 1 round(s) on sonnet; merged; functional review: overseer
- 2026-11-13 13:21 overseer: functional accept — functional accept: elide_middle in index tree and grid cells, hover full value, double-click header edge fits column; kittests green. → 6-done
