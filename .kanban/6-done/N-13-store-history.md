---
id: N-13
title: Store: persistent query history per database
type: build
complexity: standard
depends_on: [N-10, N-03]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want every query I run kept per database (not per connection), re-runs counted instead of duplicated, and favorites on top, so that I find my queries back on any profile that reaches that database.

## Scope

- `src/store/history.rs`: `HistoryEntry`, the four `Store` methods, tests

## Out of scope

- result data (never stored)
- UI (N-18)

## Acceptance criteria

- [x] `record_query` stores the trimmed SQL; running the same text again on the same `DbKey` bumps `run_count` and `last_run`, keeps `first_run` and `favorite`
- [x] the same SQL on another database or server is a separate entry
- [x] blank SQL is not recorded
- [x] `history` returns only that `DbKey`'s entries: favorites first, then newest `last_run`, at most `limit`
- [x] `filter` is a case-insensitive substring; `%`, `_` and `\` in the filter match literally
- [x] `set_history_favorite` and `delete_history` change only that entry

## Artifacts

- brief (= plan): `.kanban/briefs/N-13.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/N-13-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's feedback on the first build (Ctrl+Enter, saved connections with keychain secrets and app-enforced read-only, object explorer with favorite tables, per-database query history with favorites).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 08:57 kanban-flow: implement on local
- 2026-11-10 09:01 kanban-flow: facets accept after 1 round(s) on local; merged; functional review: overseer
- 2026-11-10 09:18 overseer: functional accept — gating reviews accepted; verify green; live suite 22/22 on 127.0.0.1:14330 → 6-done
