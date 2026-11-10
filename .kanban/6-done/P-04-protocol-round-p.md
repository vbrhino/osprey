---
id: P-04
title: Protocol: allow_write, explain, definition, catalog, cancel flag
type: build
complexity: mechanical
depends_on: [P-07]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As the UI, I want the commands and events for the override, plans, definitions, completion and cancel, so that the worker and the app cards can be built against them.

## Scope

- `src/db/protocol.rs`: the variants of `architecture.md`
- `src/db/worker.rs`: `WorkerHandle.cancel` (created in `spawn`), placeholder arms: `Explain` → `QueryFailed("not implemented")`, `Definition` → `DefinitionFailed("not implemented")`, `LoadCatalog` → nothing; `Execute` ignores `allow_write` for now
- `src/ui/session.rs`: the new events change nothing
- elsewhere only the compile fix the signature change forces (callers, struct literals, test helpers)

## Out of scope

- behaviour (P-05, P-06, P-08)

## Acceptance criteria

- [x] `Command`, `Event`, `WorkerHandle` match `architecture.md`
- [x] `cargo test -q` and the live suite compile and stay green

## Artifacts

- brief (= plan): `.kanban/briefs/P-04.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/P-04-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's second feedback round (single-use read-only override, confirm before write per database, cancel, completion, quick search, cell viewer, export/copy, tabs and pinned results, execution plans, definitions, AI via a configured command).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 10:31 kanban-flow: implement on local
- 2026-11-10 10:39 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-10 14:50 overseer: functional accept — protocol compiles into P-05..P-08; live suite exercises the new commands → 6-done
