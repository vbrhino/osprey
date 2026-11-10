---
id: P-13
title: Cell viewer: long text, JSON, XML
type: build
complexity: standard
depends_on: [P-01]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want to read a long, JSON or XML value in full and pretty-printed, so that NVARCHAR(MAX) and XML columns are usable.

## Scope

- `src/ui/cell_view.rs`: `Pretty`, `prettify`, `show_cell`, tests

## Out of scope

- editing values

## Acceptance criteria

- [x] a JSON object or array (after trimming) prettifies with 2-space indent; invalid JSON falls back to `Text`
- [x] XML starting with `<` prettifies with 2-space indent per element depth, text and attributes kept, via `roxmltree`; invalid XML falls back to `Text`
- [x] plain text returns unchanged as `Text`
- [x] `show_cell`: column name, `JSON`/`XML`/`Text` label, a read-only scrollable monospace view, a `Copy` button; NULL shows `NULL` in weak text

## Artifacts

- brief (= plan): `.kanban/briefs/P-13.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/P-13-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's second feedback round (single-use read-only override, confirm before write per database, cancel, completion, quick search, cell viewer, export/copy, tabs and pinned results, execution plans, definitions, AI via a configured command).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 11:08 kanban-flow: implement on local
- 2026-11-10 11:34 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-10 14:50 overseer: functional accept — leaf module; ACs covered by its unit tests (431 green on build); visible behaviour re-checked with the app wiring cards → 6-done
