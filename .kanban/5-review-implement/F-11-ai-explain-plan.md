---
id: F-11
title: AI: explain this plan
type: build
complexity: standard
depends_on: [F-10]
reviews:
  architecture: pending
  code-guidelines: pending
  functional: pending
  test-coverage: pending
---

## Story

As a developer, I want the assistant to read my plan, so that I get a likely cause and fix in plain words.

## Scope

- a button on the plan view builds a compact summary (operators, costs, warnings, missing indexes, skew; no row data; literals masked) and sends it through the existing AI path

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] a local-only profile never calls a remote provider (tested)
- [ ] the prompt is viewable before sending
- [ ] the summary stays under a fixed budget (tested); an estimated plan yields no actual-row claims

## Artifacts

- brief (= plan): `.kanban/briefs/F-11.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/F-11-*.md`

## Log

- 2026-11-11 `1-requirement` — from the Fable reviews of 2026-11-11 (Z backlog advice; features graded ≥ 3.0 on five criteria).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-12 00:06 kanban-flow: implement on sonnet
- 2026-11-12 00:12 kanban-flow: facets accept after 1 round(s) on sonnet; merged; functional review: overseer
