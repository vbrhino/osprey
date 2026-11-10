---
id: P-28
title: Store: AI providers
type: build
complexity: mechanical
depends_on: [P-02]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want my AI provider commands saved, one of them the default, so that the AI panel knows what to run.

## Scope

- `src/store/ai.rs`: `AiProvider`, the three methods, tests

## Out of scope

- UI (P-29)

## Acceptance criteria

- [x] `args` round-trip as a JSON array (spaces, quotes, unicode kept)
- [x] saving one with `is_default: true` clears `is_default` on all others in the same transaction
- [x] `ai_providers()` by name; delete removes one; a malformed `args` value loads as an error, not a panic

## Artifacts

- brief (= plan): `.kanban/briefs/P-28.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/P-28-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's second feedback round (single-use read-only override, confirm before write per database, cancel, completion, quick search, cell viewer, export/copy, tabs and pinned results, execution plans, definitions, AI via a configured command).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 13:54 kanban-flow: implement on local
- 2026-11-10 13:59 kanban-flow: facets accept after 1 round(s) on local; merged; functional review: overseer
- 2026-11-10 14:50 overseer: functional accept — leaf module; ACs covered by its unit tests (431 green on build); visible behaviour re-checked with the app wiring cards → 6-done
