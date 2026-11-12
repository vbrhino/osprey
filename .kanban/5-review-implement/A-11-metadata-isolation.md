---
id: A-11
title: Tree and catalog are not bent by session SET state
type: build
complexity: standard
depends_on: [A-05]
reviews:
  architecture: pending
  code-guidelines: pending
  functional: pending
  test-coverage: pending
---

## Story

As a user who typed `SET ROWCOUNT 2`, I want the object tree and completion to stay complete, so that a session setting does not hide databases.

## Scope

- metadata queries (explorer, catalog, completion, health) reset `ROWCOUNT 0`, `SHOWPLAN_* OFF`, `TEXTSIZE -1` first, or run on a second connection
- a non-default ROWCOUNT or SHOWPLAN shows a chip in the status bar

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] live: after `SET ROWCOUNT 2` the explorer lists every database
- [ ] live: after `SET SHOWPLAN_XML ON` the explorer still lists, and the chip shows

## Artifacts

- brief (= plan): `.kanban/briefs/A-11.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/A-11-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable fresh-eyes review of 2026-11-11.
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 23:11 kanban-flow: implement on sonnet
- 2026-11-11 23:23 kanban-flow: facets accept after 2 round(s) on sonnet; merged; functional review: overseer
