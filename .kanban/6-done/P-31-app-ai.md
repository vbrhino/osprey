---
id: P-31
title: App: AI panel, settings, data boundary
type: build
complexity: hard
depends_on: [P-24, P-25, P-26, P-27, P-29, P-30, P-03]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want the AI panel next to my editor, fed with the current tab's context, respecting each profile's local-only rule, so that AI help is one click away and never crosses the line I set.

## Scope

- `src/ui/app.rs`: AI thread, panel, settings window, enforcement, tests

## Out of scope

- HTTP providers, tool loop (later)

## Acceptance criteria

- [x] the right side panel has two tabs: `History`, `AI`; a `Settings` button in the connection bar opens the settings window
- [x] a request builds `ContextInput` from the active tab (SQL, selection, last error, its first result set, the catalog of the current database), `build`s, `prompt`s and sends `AiCommand::Run`
- [x] a profile with `ai_local_only` lists only `local` providers; a request with a non-local provider on such a profile is refused before anything runs (tested)
- [x] `include results` is passed through; without it the context holds no rows (tested by inspecting the prompt sent on the test channel)
- [x] `Insert` inserts at the cursor, `Replace` replaces the editor text, `Run` replaces and runs through the normal gate
- [x] the AI thread is shut down on exit

## Artifacts

- brief (= plan): `.kanban/briefs/P-31.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/P-31-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's second feedback round (single-use read-only override, confirm before write per database, cancel, completion, quick search, cell viewer, export/copy, tabs and pinned results, execution plans, definitions, AI via a configured command).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 19:43 kanban-flow: implement on local
- 2026-11-10 20:22 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-10 20:24 overseer: functional accept — local-only: 4/4 mutants killed (run-time check, panel list, flag, row opt-in); 611 unit + 43/43 live green → 6-done
