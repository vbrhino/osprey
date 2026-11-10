---
id: P-29
title: Settings: AI providers
type: build
complexity: standard
depends_on: [P-28]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As any user of this open-source tool, I want to configure my own AI commands, mark which are local and pick a default, so that the AI works with whatever setup I have.

## Scope

- `src/ui/settings.rs`: `Settings`, `SettingsAction`, `split_command`, tests

## Out of scope

- HTTP providers (later)

## Acceptance criteria

- [x] `split_command` splits on whitespace, honours `'…'` and `"…"` and backslash escapes; unclosed quote → `Err`; empty → `Err`
- [x] the window lists providers (name, command, `local`, default ★); a form with name, one `Command` line, `Local model` checkbox, `Default` checkbox; Save → `Save`, Delete (with confirm) → `Delete`
- [x] examples shown under the command field: `claude -p`, `qwen`, `ollama run qwen3`; a note: the prompt contains schema, SQL and (when you include them) result rows, so run AI CLIs without tool or file permissions

## Artifacts

- brief (= plan): `.kanban/briefs/P-29.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/P-29-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's second feedback round (single-use read-only override, confirm before write per database, cancel, completion, quick search, cell viewer, export/copy, tabs and pinned results, execution plans, definitions, AI via a configured command).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 14:09 kanban-flow: implement on local
- 2026-11-10 14:26 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-10 14:50 overseer: functional accept — leaf module; ACs covered by its unit tests (431 green on build); visible behaviour re-checked with the app wiring cards → 6-done
