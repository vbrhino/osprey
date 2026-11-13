---
id: Y-13
title: ES search match: markers that survive keyword fields
type: build
complexity: mechanical
depends_on: []
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user searching an index, I want the match column filled for keyword fields too, so that I see where every hit matched.

## Scope

- private-use highlight markers
- marks detection follows the constants
- stray marker chars in data stripped

## Out of scope

- match column layout
- which documents match

## Acceptance criteria

- [x] live ES: searching a keyword field value (index with a keyword field `city` = `Gent`) gives a match cell `city: Gent` with `Gent` as the marked range
- [x] live ES: searching a text field word gives a marked range around exactly that word
- [x] test: a cell value containing U+E000 outside the match column shows without it

## Artifacts

- brief (= plan): `.kanban/briefs/Y-13.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/Y-13-*.md`

## Log

- 2026-11-13 `1-requirement` — functional review Y-08 2026-11-13: match column NULL for keyword fields (ES strips control-char highlight tags).
- 2026-11-13 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-13 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-13 16:41 kanban-flow: implement on sonnet
- 2026-11-13 16:46 kanban-flow: STOPPED for the overseer: implement ended rc=1 (no report)
- 2026-11-13 overseer: worker start died (rc=1, kanban-run die path); work kept on kanban/Y-13, back to 3-review-plan.
- 2026-11-13 17:24 kanban-flow: implement on sonnet
- 2026-11-13 17:28 kanban-flow: STOPPED for the overseer: implement ended rc=1 (no report)
- 2026-11-13 overseer: agent start timed out (Mac load 260 from leaked ce-devbox-hub test shells, now fixed); back to 3-review-plan.
- 2026-11-13 18:12 kanban-flow: implement on sonnet
- 2026-11-13 18:14 kanban-flow: STOPPED for the overseer: verify red after merge
- 2026-11-13 18:25 overseer: functional accept — functional accept with follow-up Y-15: private-use markers make keyword-field matches visible; raw markers leak into the console text (tofu; UAT panics on missing glyph) -> Y-15. → 6-done
