---
id: M-05
title: Connection settings and their tiberius Config
type: build
complexity: mechanical
depends_on: [M-01]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want one struct for my connection settings that turns into a tiberius Config, so that the form and the DB thread share one shape.

## Scope

- `src/conn/config.rs`: `ConnConfig`, `to_tiberius`, `display_name`, tests

## Out of scope

- Windows/integrated auth
- named instances / SQL Browser
- ADO connection strings
- persisting configs

## Acceptance criteria

- [x] `to_tiberius().get_addr()` is `host:port` for the given host and port
- [x] `display_name()` is `user@host:port/db` with a database and `user@host:port` without
- [x] `to_tiberius` sets SQL Server authentication (user/password), the database only when `Some`, `trust_cert()` only when `trust_cert`, and encryption `Required` when `encrypt` else `Off`

## Artifacts

- brief (= plan): `.kanban/briefs/M-05.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/M-05-*.md`

## Log

- 2026-11-09 `1-requirement` — card written.
- 2026-11-09 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-09 `3-review-plan` — accept: one file, interface fixed in architecture.md, fits local context.
- 2026-11-09 21:21 kanban-flow: implement on local
- 2026-11-09 21:31 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-09 21:31 overseer: functional accept — setters per spec; AC3 tested via Debug after review (my brief wrongly said not to test setters) → 6-done
