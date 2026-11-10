---
id: P-14
title: App: export menu, cell viewer, copy
type: build
complexity: standard
depends_on: [P-10, P-12, P-13, P-35]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want to export a result set to a file, copy it, and see a selected cell in a viewer, so that results leave the app in the shape I need.

## Scope

- `src/ui/app.rs`: results toolbar, export thread, cell viewer panel, tests

## Out of scope

- pinning (P-24)

## Acceptance criteria

- [x] the results toolbar has `Export ▾` (one entry per `Format`) and `Copy ▾` (one per format, whole set)
- [x] export: `rfd::FileDialog` save dialog with the format's extension and a name `result-<n>.<ext>`; the write runs on a thread with a clone of the set; the status shows `exporting…` then `exported N rows to <file>` or the error
- [x] copy: writes the whole set in the chosen format to the clipboard; above 100 000 rows it asks to export instead
- [x] a selected cell shows in a bottom panel via `show_cell` (resizable, closable)
- [x] INSERT exports name the table `[dbo].[export]` unless the SQL is a single `SELECT … FROM x`, then `x` (best effort, tested)

## Artifacts

- brief (= plan): `.kanban/briefs/P-14.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/P-14-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's second feedback round (single-use read-only override, confirm before write per database, cancel, completion, quick search, cell viewer, export/copy, tabs and pinned results, execution plans, definitions, AI via a configured command).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 13:00 kanban-flow: implement on local
- 2026-11-10 13:41 kanban-flow: STOPPED for the overseer: rework round 2 ended without a report
- 2026-11-10 14:48 overseer: back to 4-implement; partial work kept; findings trimmed (5, 8, 9 overruled: outside the ACs)
- 2026-11-10 14:48 kanban-flow: implement on local
- 2026-11-10 15:20 kanban-flow: STOPPED for the overseer: implement ended rc=3 (no report)
- 2026-11-10 16:01 overseer: back to 3-review-plan; restarts fresh on the split app (depends on P-35); earlier attempt saved outside the repo
- 2026-11-10 17:53 kanban-flow: implement on local
- 2026-11-10 18:02 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-10 19:29 overseer: functional accept — export menu + cell viewer in app/export.rs; 559 unit tests green → 6-done
