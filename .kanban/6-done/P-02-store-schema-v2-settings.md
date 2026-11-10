---
id: P-02
title: Store schema v2 and confirm-before-write settings
type: build
complexity: standard
depends_on: [P-01]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want a confirm-before-write setting per database, and the store ready for tabs, AI providers and the AI-local-only flag, so that the following cards only add queries.

## Scope

- `src/store/db.rs`: migration 2
- `src/store/settings.rs`: `confirm_writes`, `set_confirm_writes`, tests

## Out of scope

- using the setting (P-10)
- tabs, providers, profile flag queries (P-22, P-28, P-03)

## Acceptance criteria

- [x] migration 2 adds `db_settings`, `ai_providers`, `tabs` and `profiles.ai_local_only INTEGER NOT NULL DEFAULT 0` as in `architecture.md`, and sets `user_version = 2`
- [x] a version-1 store file with a profile opens, migrates to 2 and keeps the profile
- [x] `confirm_writes` of a key never set is `None`; after `set_confirm_writes(key, true)` it is `Some(true)`, after `false` `Some(false)`
- [x] settings of two databases on one server, and of one database name on two servers, are independent

## Artifacts

- brief (= plan): `.kanban/briefs/P-02.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/P-02-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's second feedback round (single-use read-only override, confirm before write per database, cancel, completion, quick search, cell viewer, export/copy, tabs and pinned results, execution plans, definitions, AI via a configured command).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 10:11 kanban-flow: implement on local
- 2026-11-10 10:14 kanban-flow: facets accept after 1 round(s) on local; merged; functional review: overseer
- 2026-11-10 14:50 overseer: functional accept — schema v2 migration and settings covered; 428 unit tests green → 6-done
