---
id: Y-06
title: Select whole rows in the grid and copy them
type: build
complexity: standard
depends_on: [Y-05]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want to select one or more rows and copy them, so that I can paste results elsewhere.

## Scope

- #-cell click, Shift-click range, Ctrl-click toggle
- Ctrl+C copies rows (with header) or a block
- context menu Copy / Copy with header

## Out of scope

- export changes
- column selection

## Acceptance criteria

- [x] kittest: click # of row 2, Shift-click # of row 4, Ctrl+C: clipboard holds header + rows 2-4 as TSV
- [x] kittest: Ctrl-click # toggles a row in and out of the selection
- [x] kittest: on a grid sorted descending, copying selected rows yields the rows as shown, not as stored
- [x] kittest: a selected block of cells copies as TSV without header; one cell copies only its text
- [x] kittest: with a text edit focused, Ctrl+C does not overwrite the clipboard with grid content

## Artifacts

- brief (= plan): `.kanban/briefs/Y-06.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/Y-06-*.md`

## Log

- 2026-11-13 `1-requirement` — owner feedback 2026-11-13 (WSL): Ctrl+A closes the app; clipped headers; long index names; row select/copy; ES hits without visible match.
- 2026-11-13 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-13 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-13 11:47 kanban-flow: implement on sonnet
- 2026-11-13 11:59 kanban-flow: facets accept after 2 round(s) on sonnet; merged; functional review: overseer
- 2026-11-13 13:20 overseer: functional accept — functional accept: row select via # (click/shift/ctrl), Ctrl+C rows with header or block TSV, sorted grid copies display order; kittests green. → 6-done
