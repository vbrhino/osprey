---
id: N-10
title: Store: open the SQLite file and create the schema
type: build
complexity: standard
depends_on: [N-01]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As the app, I want one local SQLite file with a versioned schema, so that profiles, history and favorites survive restarts and later cards can add tables safely.

## Scope

- `src/store/db.rs`: `StoreError`, `Store`, `open_default`, `open`, `open_in_memory`, `conn`, migrations, tests

## Out of scope

- queries on the tables (N-11, N-13, N-14)

## Acceptance criteria

- [x] `open_default` uses `directories::ProjectDirs::from("", "", "mssql-ui")` → `data_dir()/store.sqlite3`, creating the directory; no data dir → `NoDataDir`
- [x] opening sets `journal_mode=WAL` (file only), `foreign_keys=ON`, `busy_timeout` 2 s
- [x] migration 1 creates the three tables of `architecture.md` (`profiles`, `history` with the unique key and an index on `(server_name, database, last_run)`, `favorite_tables`) and sets `user_version = 1`
- [x] opening an existing store does not re-run a migration (data survives a reopen of the same file)
- [x] a store with a `user_version` newer than this build knows is refused with a clear error, not silently used

## Artifacts

- brief (= plan): `.kanban/briefs/N-10.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/N-10-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's feedback on the first build (Ctrl+Enter, saved connections with keychain secrets and app-enforced read-only, object explorer with favorite tables, per-database query history with favorites).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 08:27 kanban-flow: implement on local
- 2026-11-10 08:40 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-10 09:18 overseer: functional accept — gating reviews accepted; verify green; live suite 22/22 on 127.0.0.1:14330 → 6-done
