---
id: A-17
title: Confirm dialog shows what runs
type: build
complexity: mechanical
depends_on: [A-13]
reviews:
  architecture: pending
  code-guidelines: pending
  functional: pending
  test-coverage: pending
---

## Story

As a user confirming a write, I want to see every write in the script, so that I confirm what really runs.

## Scope

- the confirm dialog shows the full script scrollable, or a list of every refused statement with line numbers, plus batch and statement counts

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] test: a script with writes on lines 3 and 40 lists both
- [ ] the counts are shown

## Artifacts

- brief (= plan): `.kanban/briefs/A-17.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/A-17-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable fresh-eyes review of 2026-11-11.
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 11:14 kanban-flow: implement on sonnet
- 2026-11-12 implement r3 — statement count dropped from the dialog: T-SQL needs no `;` between statements and the read-only gate has no statement splitter to reuse, so any count would understate what runs; dialog shows lines and batches.
- 2026-11-12 11:19 kanban-flow: facets accept after 3 round(s) on opus; merged; functional review: overseer
