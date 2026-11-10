---
id: P-03
title: Profiles: AI local-only flag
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

As a user with sensitive client connections, I want a per-profile switch that only allows local AI providers, so that their schema and data never reach a cloud model.

## Scope

- `src/store/profiles.rs`: `Profile.ai_local_only`, stored and loaded, test
- `src/ui/profiles.rs`: checkbox `AI: local providers only` in the form
- elsewhere only the compile fix the signature change forces (callers, struct literals, test helpers)

## Out of scope

- enforcing it (P-31)

## Acceptance criteria

- [x] `ai_local_only` round-trips through `save_profile` / `profiles()`
- [x] the form shows and edits it; a new profile starts with it off

## Artifacts

- brief (= plan): `.kanban/briefs/P-03.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/P-03-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's second feedback round (single-use read-only override, confirm before write per database, cancel, completion, quick search, cell viewer, export/copy, tabs and pinned results, execution plans, definitions, AI via a configured command).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 10:14 kanban-flow: implement on local
- 2026-11-10 10:20 kanban-flow: facets accept after 1 round(s) on local; merged; functional review: overseer
- 2026-11-10 14:50 overseer: functional accept — ai_local_only round-trips; unit tests green → 6-done
