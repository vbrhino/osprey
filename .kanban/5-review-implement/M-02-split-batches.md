---
id: M-02
title: Split a SQL script into batches on GO lines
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

As a user running a script, I want `GO` lines to separate batches the way SSMS does, so that scripts with several batches run as written.

## Scope

- `src/sql/batch.rs`: `split_batches` and its tests

## Out of scope

- `GO <count>` repetition
- any other file

## Acceptance criteria

- [ ] `"SELECT 1\nGO\nSELECT 2"` → `["SELECT 1", "SELECT 2"]`
- [ ] `go`, `Go` and `  GO  ` (alone on a line, any case, surrounding whitespace) split; `GOTO x` and `SELECT 1 GO` do not
- [ ] a `GO` line inside a multi-line '…' string (including one with an escaped `''`), a multi-line /* */ comment, or a multi-line [..] identifier does not split
- [ ] `\r\n` line endings split the same as `\n`, and no `\r` remains in the batches
- [ ] batches are trimmed; empty or whitespace-only batches (e.g. a trailing GO, `GO\nGO`) are dropped

## Artifacts

- brief (= plan): `.kanban/briefs/M-02.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/M-02-*.md`

## Log

- 2026-11-09 `1-requirement` — card written.
- 2026-11-09 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-09 `3-review-plan` — accept: one file, interface fixed in architecture.md, fits local context.
- 2026-11-09 21:04 kanban-flow: implement on local
- 2026-11-09 21:12 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
