---
id: M-11
title: Connection form
type: build
complexity: mechanical
depends_on: [M-05]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want a small form for host, port, database, user and password, so that I can connect without writing a connection string.

## Scope

- `src/ui/connect.rs`: `validate`, `ConnectForm`, tests for `validate`

## Out of scope

- saving connections
- testing the connection from the form

## Acceptance criteria

- [x] `validate` rejects an empty or whitespace-only host, port 0, and an empty user, each with its own message
- [x] `validate` accepts an empty password
- [x] `ConnectForm::new()` defaults: host `localhost`, port 1433, user `sa`, trust_cert and encrypt on
- [x] the Connect button returns `Some(cfg)` only when `validate` passes, else shows the error in red (checked by the overseer)
- [x] an empty database field gives `database: None`

## Artifacts

- brief (= plan): `.kanban/briefs/M-11.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/M-11-*.md`

## Log

- 2026-11-09 `1-requirement` — card written.
- 2026-11-09 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-09 `3-review-plan` — accept: one file, interface fixed in architecture.md, fits local context.
- 2026-11-09 21:42 kanban-flow: implement on local
- 2026-11-09 21:50 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-09 21:50 overseer: functional accept — form reads/writes cfg.database directly (prefill-safe); between submits cfg.database may hold Some("") — documented, only the returned cfg is normalised → 6-done
