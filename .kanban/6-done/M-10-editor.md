---
id: M-10
title: SQL editor with run-selection shortcut
type: build
complexity: standard
depends_on: [M-01]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want to press Cmd/Ctrl+Enter to run the selected SQL or the whole buffer, so that I can run one statement out of a larger script.

## Scope

- `src/ui/editor.rs`: `sql_to_run`, `Editor`, tests for `sql_to_run`

## Out of scope

- syntax highlighting
- autocomplete
- multiple tabs

## Acceptance criteria

- [x] no selection or an empty selection → the whole text, trimmed
- [x] a selection → that text, trimmed; ranges are char indices, so a selection after multi-byte chars (`é`, `€`) returns the right slice
- [x] a reversed range (start > end) is treated as the same selection
- [x] a range past the end is clamped to the text
- [x] Cmd/Ctrl+Enter makes `show` return `Some(sql)` and does not insert a newline; whitespace-only SQL returns `None` (checked by the overseer)

## Artifacts

- brief (= plan): `.kanban/briefs/M-10.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/M-10-*.md`

## Log

- 2026-11-09 `1-requirement` — card written.
- 2026-11-09 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-09 `3-review-plan` — accept: one file, interface fixed in architecture.md, fits local context.
- 2026-11-09 21:36 kanban-flow: implement on local
- 2026-11-09 21:42 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-09 21:43 overseer: functional accept — shortcut-gated run (round-1 every-frame bug fixed, now unit-tested via run_request); char→byte selection tested → 6-done
