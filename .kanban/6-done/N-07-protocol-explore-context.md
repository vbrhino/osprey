---
id: N-07
title: Protocol: explore, use database, context events
type: build
complexity: mechanical
depends_on: [N-06, N-03]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As the UI, I want commands to explore the catalog and switch database, and events that report the current database, so that the explorer and the history can follow the server.

## Scope

- `src/db/protocol.rs`: new `Command` and `Event` variants
- `src/db/worker.rs` and `src/ui/session.rs`: only the match arms needed to compile (worker: `Explore`/`UseDatabase` answer `ExploreFailed`/`UseFailed` with message `"not implemented"`; session: new events change nothing)

## Out of scope

- worker behaviour (N-08, N-09)
- session behaviour (N-15)

## Acceptance criteria

- [x] `Command` and `Event` match `architecture.md` exactly
- [x] `cargo test -q` stays green with the placeholder arms

## Artifacts

- brief (= plan): `.kanban/briefs/N-07.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/N-07-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's feedback on the first build (Ctrl+Enter, saved connections with keychain secrets and app-enforced read-only, object explorer with favorite tables, per-database query history with favorites).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 08:22 kanban-flow: implement on local
- 2026-11-10 08:27 kanban-flow: facets accept after 1 round(s) on local; merged; functional review: overseer
- 2026-11-10 09:18 overseer: functional accept — gating reviews accepted; verify green; live suite 22/22 on 127.0.0.1:14330 → 6-done
