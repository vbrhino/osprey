---
id: P-26
title: AI tasks: prompts and SQL blocks
type: build
complexity: standard
depends_on: [P-25]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want Ask, Explain, Optimize, Format and Fix to send clear instructions and to get SQL back that the app can insert or run.

## Scope

- `src/ai/tasks.rs`: `Task`, `prompt`, `sql_blocks`, tests

## Out of scope

- running (P-27)

## Acceptance criteria

- [x] `prompt` = fixed rules (SQL Server T-SQL; answer runnable SQL in ```sql blocks; use only tables and columns from the schema section, say so when something is missing; on a read-only connection never propose writes unless asked) + `context.render()` + a task section
- [x] task texts: Ask → the user's text; Explain → explain the SQL (or selection) step by step, no SQL block needed; Optimize → a faster equivalent with the reason, keep results identical; Format → the same SQL formatted (uppercase keywords, one clause per line), nothing else changed; FixError → fix the SQL for the last error
- [x] `sql_blocks` returns ```sql and untagged ``` blocks in order, trimmed, not other languages; an unclosed final block counts (streamed answers)

## Artifacts

- brief (= plan): `.kanban/briefs/P-26.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/P-26-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's second feedback round (single-use read-only override, confirm before write per database, cancel, completion, quick search, cell viewer, export/copy, tabs and pinned results, execution plans, definitions, AI via a configured command).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 13:56 kanban-flow: implement on local
- 2026-11-10 14:09 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-10 14:50 overseer: functional accept — leaf module; ACs covered by its unit tests (431 green on build); visible behaviour re-checked with the app wiring cards → 6-done
