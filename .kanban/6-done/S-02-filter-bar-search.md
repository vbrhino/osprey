---
id: S-02
title: Filter bar: a search box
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

As a user, I want one box to type words in before any chip, so that a plain search is one step.

## Scope

- `src/ui/filter_bar.rs`: `show_filter_bar(.., search: Option<&mut String>)`; its callers pass `None`

## Out of scope

- wiring for Elasticsearch (S-04)

## Acceptance criteria

- [x] with `Some(text)` the bar starts with a text box (hint `Search all fields`, MAGNIFYING_GLASS icon) whose Enter returns `Apply`; with `None` nothing changes
- [x] existing filter bar tests pass; a new test types in the box, presses Enter and gets `Apply` with the text set

## Artifacts

- brief (= plan): `.kanban/briefs/S-02.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/S-02-*.md`

## Log

- 2026-11-11 `1-requirement` — card written from the owner's request of 2026-11-11 evening (dummy-proof Elasticsearch search, server health, easy install).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 21:27 kanban-flow: implement on sonnet
- 2026-11-11 21:33 kanban-flow: facets accept after 1 round(s) on sonnet; merged; functional review: overseer
- 2026-11-11 22:31 overseer: functional accept — round S verified at Merge S-10: live SQL 47, Redis 17, ES 7, UAT 10 green; UAT screenshots show chips → DSL → 2 hits and the health popup → 6-done
