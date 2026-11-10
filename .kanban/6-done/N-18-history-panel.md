---
id: N-18
title: History panel: query log of the current database
type: build
complexity: standard
depends_on: [N-13]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want a panel listing my earlier queries on this database, newest first with favorites on top, searchable, so that I can load, re-run or star a query in one click.

## Scope

- `src/ui/history.rs`: `HistoryAction`, `HistoryPanel`, `preview`, `relative_time`, tests

## Out of scope

- loading entries (the app calls the store on context or filter change)

## Acceptance criteria

- [x] `preview` collapses whitespace runs (newlines included) to one space, trims, and cuts at `max_chars` characters (not bytes) with `…`
- [x] `relative_time`: < 1 min `just now`, < 1 h `N min ago`, < 24 h `N h ago`, < 7 d `N d ago`, else `YYYY-MM-DD` (UTC); a future time reads `just now`
- [x] a filter box on top; editing it returns `FilterChanged` (the app reloads with `filter()`)
- [x] each row: `★`/`☆` toggle (→ `SetFavorite`), the preview (hover: full SQL), run count and relative time; click → `Load(sql)`, double-click → `Run(sql)`, context menu `Delete` → `Delete(id)`
- [x] an empty list says `No queries yet on this database`

## Artifacts

- brief (= plan): `.kanban/briefs/N-18.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/N-18-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's feedback on the first build (Ctrl+Enter, saved connections with keychain secrets and app-enforced read-only, object explorer with favorite tables, per-database query history with favorites).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 09:28 kanban-flow: implement on local
- 2026-11-10 09:46 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-10 10:09 overseer: functional accept — gating reviews accepted; build HEAD verify green (247 tests), live 22/22 → 6-done
