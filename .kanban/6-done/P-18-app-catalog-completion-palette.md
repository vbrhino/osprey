---
id: P-18
title: App: catalog, completion, quick search, definitions
type: build
complexity: hard
depends_on: [P-14, P-08, P-16, P-17]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want completion, quick search, go-to-definition and Script definition to use the current database's catalog, and the explorer to toggle confirm-writes, so that these features work together.

## Scope

- `src/ui/app.rs`: catalog cache, actions, tests
- `src/ui/explorer.rs`: context menu entries `Script definition` (objects) and `Confirm writes` (databases)

## Out of scope

- tabs (P-24): a definition opens in the editor for now

## Acceptance criteria

- [x] on `ContextChanged`: `LoadCatalog` for the database unless cached for that `DbKey`; `Catalog` events fill the cache; the editor and palette get the current database's objects
- [x] Ctrl+P opens the palette; `SelectTop` → editor text `select_top_sql` and run; `Definition` → `Command::Definition`; `InsertName` → inserted at the editor cursor
- [x] `GoToDefinition` resolves the identifier in the catalog (schema optional; `dbo` first) and sends `Definition`; unknown → status `not found: <name>`
- [x] a `Definition` answer replaces the editor text (P-24 moves it to a new tab); `DefinitionFailed` → status in red
- [x] explorer: `Script definition` on objects → `ExplorerAction::ScriptDefinition` → `Definition`; `Confirm writes` (checked when on) on databases → `SetConfirmWrites { database, on }` → stored for that database

## Artifacts

- brief (= plan): `.kanban/briefs/P-18.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/P-18-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's second feedback round (single-use read-only override, confirm before write per database, cancel, completion, quick search, cell viewer, export/copy, tabs and pinned results, execution plans, definitions, AI via a configured command).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 18:02 kanban-flow: implement on local
- 2026-11-10 18:26 kanban-flow: facets accept after 3 round(s) on local; merged; functional review: overseer
- 2026-11-10 19:29 overseer: functional accept — catalog/completion/palette/definition wiring; live definition tests green → 6-done
