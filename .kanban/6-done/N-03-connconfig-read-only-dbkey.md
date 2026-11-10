---
id: N-03
title: ConnConfig: read_only, redacted Debug, DbKey
type: build
complexity: standard
depends_on: []
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user with client credentials, I want a connection to carry its read-only flag and never print its password, so that the gate knows what to enforce and no panic or log leaks a secret.

## Scope

- `src/conn/config.rs`: `read_only` field, hand-written `Debug`, `DbKey`, tests
- every struct literal of `ConnConfig` elsewhere gains `read_only: false` (compile fix only)

## Out of scope

- using `read_only` anywhere (N-08 does)
- `to_tiberius` and `display_name` behaviour

## Acceptance criteria

- [x] `format!("{:?}", cfg)` never contains the password; a non-empty password prints as `"***"`, an empty one as `""`
- [x] `Debug` still shows every other field, including `read_only`
- [x] `DbKey` exists exactly as in `architecture.md`
- [x] `to_tiberius` and `display_name` are unchanged (existing tests stay green)

## Artifacts

- brief (= plan): `.kanban/briefs/N-03.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/N-03-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's feedback on the first build (Ctrl+Enter, saved connections with keychain secrets and app-enforced read-only, object explorer with favorite tables, per-database query history with favorites).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 08:02 kanban-flow: implement on local
- 2026-11-10 08:09 kanban-flow: facets accept after 1 round(s) on local; merged; functional review: overseer
- 2026-11-10 09:18 overseer: functional accept — gating reviews accepted; verify green; live suite 22/22 on 127.0.0.1:14330 → 6-done
