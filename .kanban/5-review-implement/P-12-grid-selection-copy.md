---
id: P-12
title: Grid: cell selection and copy
type: build
complexity: standard
depends_on: [P-11]
reviews:
  architecture: pending
  code-guidelines: pending
  functional: pending
  test-coverage: pending
---

## Story

As a user, I want to select a cell in the grid and copy it or its row, so that I can take a value out without exporting the whole set.

## Scope

- `src/ui/grid.rs`: `Selection`, new `show_grid` signature, `row_tsv`, tests
- elsewhere only the compile fix the signature change forces (callers, struct literals, test helpers)

## Out of scope

- multi-cell ranges
- the cell viewer (P-13)

## Acceptance criteria

- [ ] clicking a cell selects it (highlighted); `show_grid` returns the selection
- [ ] with a selection and the grid hovered: Ctrl+C (Cmd+C on macOS) copies the cell text (`NULL` → empty), Ctrl+Shift+C the row as TSV
- [ ] arrow keys move the selection within bounds, scrolling it into view
- [ ] `row_tsv` uses the TSV rules of `export`

## Artifacts

- brief (= plan): `.kanban/briefs/P-12.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/P-12-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's second feedback round (single-use read-only override, confirm before write per database, cancel, completion, quick search, cell viewer, export/copy, tabs and pinned results, execution plans, definitions, AI via a configured command).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 10:41 kanban-flow: implement on local
- 2026-11-10 11:08 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
