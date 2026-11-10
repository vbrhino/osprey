---
id: N-08
title: Worker: enforce read-only, report context, USE
type: build
complexity: hard
depends_on: [N-07, N-05]
reviews:
  architecture: pending
  code-guidelines: pending
  functional: pending
  test-coverage: pending
---

## Story

As a user on a read-only connection, I want the DB thread to refuse writing scripts and undo anything that slipped through, and I want the app to always know which database my queries run in, so that read-only is guaranteed and history lands on the right database.

## Scope

- `src/db/worker.rs`: read-only gate + rollback backstop in `Execute`, context query, `UseDatabase`, tests
- `tests/live.rs`: live tests for the criteria marked (live)

## Out of scope

- `Explore` (N-09)
- UI

## Acceptance criteria

- [ ] the worker keeps `cfg.read_only` of the open connection; it is cleared on `Disconnect` and on a failed connect
- [ ] read-only + refused script: `QueryFailed` with the `Refused` text, and nothing is sent to the server (no batch runs)
- [ ] read-only + allowed script: `BEGIN TRANSACTION` before the batches and `IF @@TRANCOUNT > 0 ROLLBACK TRANSACTION` after them, also after a failed batch; a failing rollback is reported as `QueryFailed` (live: a read-only `SELECT` returns its rows)
- [ ] not read-only: no gate, no transaction (existing behaviour)
- [ ] after a successful connect: `ContextChanged(DbKey)` from `SELECT CAST(SERVERPROPERTY('ServerName') AS nvarchar(128)), DB_NAME()`, sent after `Connected` (live: database is `master` without a database in the config)
- [ ] after every `Execute` and `UseDatabase`: the context query again, `ContextChanged` only when the key changed (live: `USE tempdb` in a script yields `ContextChanged` with `tempdb`)
- [ ] `UseDatabase(db)`: runs `USE <quote_ident(db)>`; failure → `UseFailed { database, message }`; not connected → `UseFailed` with `not connected` (live)
- [ ] read-only blocks a write (live: `SELECT 1 AS x INTO #t` on a read-only connection fails with the gate's message)

## Artifacts

- brief (= plan): `.kanban/briefs/N-08.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/N-08-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's feedback on the first build (Ctrl+Enter, saved connections with keychain secrets and app-enforced read-only, object explorer with favorite tables, per-database query history with favorites).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 08:36 kanban-flow: implement on local
- 2026-11-10 08:49 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
