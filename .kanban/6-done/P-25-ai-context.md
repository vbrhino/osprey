---
id: P-25
title: AI context: the app state the AI may see
type: build
complexity: hard
depends_on: [P-07, P-03]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As the AI integration, I want one function that turns the app state into a bounded, privacy-aware context, so that every provider and task understands the same inputs and never sees data it was not given.

## Scope

- `src/ai/context.rs`: `AiContext`, `ResultSummary`, `ContextInput`, `build`, `render`, tests

## Out of scope

- prompts (P-26)
- sending (P-27)

## Acceptance criteria

- [x] `tables` = catalog objects named in the SQL (via `identifier_at`-style matching on tokens: `[s].[t]`, `s.t`, bare `t` matching any schema, dbo first), each with columns and types, at most 30 objects
- [x] `result` is `None` when `include_rows` is false, whatever `result` holds; else columns + `row_count` + at most 50 rows, each cell cut at 200 chars with `…`
- [x] no password, host or user name ever appears (the input has none; a test builds a context and asserts the rendered text holds only what the input gave)
- [x] `render` is deterministic: sections `## Database` (server, database, environment, read-only), `## Schema` (tables as `CREATE TABLE`-like lines), `## SQL` (fenced), `## Selection`, `## Last error`, `## Result`; empty sections omitted; schema first so it can be cached
- [x] result rows render as a Markdown table

## Artifacts

- brief (= plan): `.kanban/briefs/P-25.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/P-25-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's second feedback round (single-use read-only override, confirm before write per database, cancel, completion, quick search, cell viewer, export/copy, tabs and pinned results, execution plans, definitions, AI via a configured command).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 13:41 kanban-flow: implement on local
- 2026-11-10 13:56 kanban-flow: facets accept after 3 round(s) on local; merged; functional review: overseer
- 2026-11-10 14:50 overseer: functional accept — rows only on opt-in, 50 rows, 200 chars: 3/3 mutants killed → 6-done
