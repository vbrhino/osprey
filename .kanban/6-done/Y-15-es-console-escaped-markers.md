---
id: Y-15
title: ES console shows highlight tags escaped, not as raw private-use chars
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

As a user searching an index, I want the request in the console to be readable, so that no tofu boxes show.

## Scope

- console text escapes the highlight tags
- detection of marks still works

## Out of scope

- match column layout
- which documents match

## Acceptance criteria

- [x] UAT `finding_paid_orders_of_one_customer_without_a_query` passes (live ES)
- [x] test: the console text of a search contains `\\ue000` and no raw U+E000/U+E001
- [x] live ES: the match column still shows the marked range for a keyword field (existing Y-13 test stays green)

## Artifacts

- brief (= plan): `.kanban/briefs/Y-15.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/Y-15-*.md`

## Log

- 2026-11-13 `1-requirement` — functional review Y-13 2026-11-13: raw U+E000/U+E001 in the console text (UAT panics on missing glyph).
- 2026-11-13 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-13 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-13 18:25 kanban-flow: implement on sonnet
- 2026-11-13 18:28 kanban-flow: facets accept after 1 round(s) on sonnet; merged; functional review: overseer
- 2026-11-13 18:28 overseer: functional accept — functional accept: console shows \ue000/\ue001 escaped; UAT finding_paid_orders green, match column 'city: Gent' marked and city cell accented (screenshot checked); lib 1584 + live_es 19 green. → 6-done
