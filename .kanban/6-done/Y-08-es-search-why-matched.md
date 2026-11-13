---
id: Y-08
title: ES search: show where each hit matched
type: build
complexity: hard
depends_on: [Y-07]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user searching an index, I want to see where each hit matched, so that results I cannot explain make sense.

## Scope

- highlight in the search request
- highlight parsed per hit
- match column with the fragment
- matched cells accented

## Out of scope

- changing which documents match
- console tab
- SQL and Redis

## Acceptance criteria

- [x] test: a search body with text carries the highlight block; without text it has none
- [x] test: reply parsing keeps field and fragment per hit, markers mapped to ranges
- [x] live ES: a document matching only in a field not shown by default gets a match column naming that field
- [x] live ES: a term matching after the first line of a value is shown in the match fragment
- [x] kittest: matched cells are drawn with the accent background; no markers appear in any cell

## Artifacts

- brief (= plan): `.kanban/briefs/Y-08.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/Y-08-*.md`

## Log

- 2026-11-13 `1-requirement` — owner feedback 2026-11-13 (WSL): Ctrl+A closes the app; clipped headers; long index names; row select/copy; ES hits without visible match.
- 2026-11-13 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-13 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-13 12:07 kanban-flow: implement on opus
- 2026-11-13 12:57 kanban-flow: facets accept after 2 round(s) on opus; merged; functional review: overseer
- 2026-11-13 13:21 overseer: functional accept — functional accept with follow-up Y-13: request, parsing, match column and accent in place; UAT shows match NULL for keyword fields because ES strips control-char highlight tags (verified with curl) -> Y-13 switches to private-use markers. → 6-done
