---
id: M-09
title: Virtualized result grid
type: build
complexity: standard
depends_on: [M-03]
reviews:
  architecture: pending
  code-guidelines: pending
  functional: pending
  test-coverage: pending
---

## Story

As a user, I want to scroll a million-row result smoothly, so that big results are as usable as small ones.

## Scope

- `src/ui/grid.rs`: `column_widths`, `show_grid`, tests for `column_widths`

## Out of scope

- sorting, filtering, selection, copy
- computing widths per frame (the caller caches them)

## Acceptance criteria

- [ ] `column_widths` uses the larger of header and cell length in chars (not bytes: `é` counts 1)
- [ ] a NULL cell counts as 4 chars (`NULL`)
- [ ] only the first `sample_rows` rows are measured
- [ ] each width is `chars * char_width` clamped to `[min, max]`
- [ ] `show_grid` renders a row-number column plus one column per result column with `TableBuilder ... body(|b| b.rows(..))`, so only visible rows are laid out (checked by the overseer at 1 M rows)

## Artifacts

- brief (= plan): `.kanban/briefs/M-09.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/M-09-*.md`

## Log

- 2026-11-09 `1-requirement` — card written.
- 2026-11-09 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-09 `3-review-plan` — accept: one file, interface fixed in architecture.md, fits local context.
- 2026-11-09 21:30 kanban-flow: implement on local
- 2026-11-09 21:36 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
