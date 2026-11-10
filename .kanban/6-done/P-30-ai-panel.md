---
id: P-30
title: AI panel: ask, explain, optimize, format, fix
type: build
complexity: standard
depends_on: [P-27, P-26]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want an AI panel where I ask in plain words or press Explain/Optimize/Format/Fix, see the answer stream in, and put its SQL into my editor with one click.

## Scope

- `src/ui/ai_panel.rs`: `AiPanel`, `AiAction`, tests

## Out of scope

- context building and enforcement (P-31)

## Acceptance criteria

- [x] a provider combo (default preselected; providers the profile may not use are not listed — the app passes the allowed ones), a multi-line input, buttons `Ask` (Ctrl+Enter in the input), `Explain`, `Optimize`, `Format`, `Fix error` (enabled only with an error), `include results` checkbox (off by default, reset after each request), `Cancel` while running
- [x] the answer streams in as text; each SQL block (from `sql_blocks` on the text so far) renders as a code box with `Insert`, `Replace`, `Run` buttons
- [x] `apply` appends only chunks of the current request; `Done`/`Failed` end it (failure shown in red)
- [x] no providers: the panel says `Configure an AI command in Settings`

## Artifacts

- brief (= plan): `.kanban/briefs/P-30.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/P-30-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's second feedback round (single-use read-only override, confirm before write per database, cancel, completion, quick search, cell viewer, export/copy, tabs and pinned results, execution plans, definitions, AI via a configured command).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 14:24 kanban-flow: implement on local
- 2026-11-10 14:46 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-10 14:50 overseer: functional accept — leaf module; ACs covered by its unit tests (431 green on build); visible behaviour re-checked with the app wiring cards → 6-done
