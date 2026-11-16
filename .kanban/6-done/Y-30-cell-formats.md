---
id: Y-30
title: Number, date and NULL format for the grid
type: build
complexity: hard
depends_on: [Y-29]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a Belgian user, I want numbers with a decimal comma and dot thousands, dates as I read them and NULL drawn my way, so that results read naturally and paste into Excel as numbers.

## Scope

- `Preferences` ▸ `Grid` ▸ `Numbers`: `1,234.56` / `1.234,56` / `1234.56` (default); `Dates`: `2026-11-16` (default) / `16/11/2026`; `NULL`: `NULL` (default) / `∅` / empty
- the grid and the plain copy (Ctrl+C TSV) use them

## Out of scope

- CSV/JSON export, Copy as INSERT / IN-list / Markdown / JSON, the cell viewer's raw value: they keep the canonical SQL form
- time zones

## Acceptance criteria

- [x] test: with `1.234,56`, a decimal `1234.5` shows `1.234,5`, a bigint `1234567` shows `1.234.567`, an int column holding a year `2026` shows `2.026` (all integer columns group), a varchar `1234.5` shows unchanged
- [x] test: with `16/11/2026`, a date shows `16/11/2026`, a datetime2 `16/11/2026 14:03:07.1234567`; time-only and datetimeoffset keep their time and offset parts
- [x] test: Copy as INSERT and the JSON export of the same rows produce exactly the text they produce with the defaults
- [x] test: Ctrl+C TSV of a selection uses the chosen formats; NULL `empty` copies an empty field
- [x] kittest: NULL `∅` draws `∅` in the weak colour; switching formats redraws open results without re-running the query
- [x] perf: with the defaults the grid does no per-cell work beyond today's (formatting returns the borrowed text); the 1M-row grid bench stays within 5% (release)

## Artifacts

- brief (= plan): `.kanban/briefs/Y-30.md`
- design: `.kanban/architecture.md` (section "Object tree views")
- renders: https://claude.ai/artifact/4yBTFVL3HsyTzoZ9pgxFoX
- reports: `.kanban/reports/Y-30-*.md`

## Log

- 2026-11-16 `1-requirement` — owner 2026-11-16: "naast 'File' ook Preferences: 'Table -> View Options', 'Font -> Compact/Normal/Big', en nadenken over customization"; owner picked from the proposals: number format, date + NULL, editor settings, prod read-only by default, reconnect at start.
- 2026-11-16 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-16 `3-review-plan` — accept.
- 2026-11-16 19:58 kanban-flow: implement on local
- 2026-11-16 20:30 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-16 20:38 overseer: functional accept — functional accept: number/date/NULL display formats on visible cells and plain TSV copy; INSERT/JSON exports canonical; default path unchanged (perf_frames within noise, report r1). → 6-done
