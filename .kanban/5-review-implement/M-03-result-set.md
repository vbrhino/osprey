---
id: M-03
title: ResultSet: one result set in a single text arena
type: build
complexity: standard
depends_on: [M-01]
reviews:
  architecture: pending
  code-guidelines: pending
  functional: pending
  test-coverage: pending
---

## Story

As the grid, I want all cell text of a result in one contiguous arena with a NULL bitset, so that a million rows cost one allocation per growth step instead of one per cell.

## Scope

- `src/model/result.rs`: `ColumnMeta`, `CapacityError`, `ResultSet` and tests

## Out of scope

- formatting of SQL values (M-04)
- a test that actually fills 4 GiB (too large for a unit test)

## Acceptance criteria

- [ ] cells pushed for 2 columns × 3 rows read back via `cell(row, col)` in row-major order, including multi-byte UTF-8 text
- [ ] a NULL cell (`write` returns false) reads `None`; an empty string reads `Some("")`
- [ ] `row_count()` counts complete rows only (5 cells pushed into 2 columns → 2)
- [ ] `append` keeps every cell and every NULL of both sides, also when `self` holds a cell count that is not a multiple of 64 (bitset shift)
- [ ] `append` of an empty `ResultSet` leaves `self` unchanged
- [ ] `push_cell`/`append` return `CapacityError` instead of overflowing when text would exceed `u32::MAX` bytes (checked with `u32::try_from`)

## Artifacts

- brief (= plan): `.kanban/briefs/M-03.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/M-03-*.md`

## Log

- 2026-11-09 `1-requirement` — card written.
- 2026-11-09 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-09 `3-review-plan` — accept: one file, interface fixed in architecture.md, fits local context.
- 2026-11-09 21:04 kanban-flow: implement on local
- 2026-11-09 21:21 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
