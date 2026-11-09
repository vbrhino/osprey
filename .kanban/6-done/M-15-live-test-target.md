---
id: M-15
title: Live tests take their server from the environment, no default port
type: build
complexity: mechanical
depends_on: [M-08]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As the developer, I want the live tests to reach only the server I name, so that they never send logins to whatever happens to listen on localhost:1433 (on this Mac: a tunnel to a client database).

## Scope

- `tests/live.rs`: host and port from `MSSQL_TEST_HOST` / `MSSQL_TEST_PORT`, both required alongside `MSSQL_TEST_PASSWORD`; a test without them fails with a message naming the three variables
- the file's `//!` doc names the three variables

## Out of scope

- any change under `src/`

## Acceptance criteria

- [x] `tests/live.rs` contains no literal port or host
- [x] `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD=… cargo test --test live -- --ignored` is green (checked by the overseer)

## Artifacts

- brief: `.kanban/briefs/M-15.md`

## Log

- 2026-11-09 `1-requirement` — card written after live tests on default port 1433 reached a client server through a local tunnel.
- 2026-11-09 `3-review-plan` — brief written; accept.
- 2026-11-09 22:20 kanban-flow: implement on local
- 2026-11-09 22:22 kanban-flow: facets accept after 1 round(s) on local; merged; functional review: overseer
- 2026-11-09 22:22 overseer: functional accept — no literal host/port; live suite green via MSSQL_TEST_HOST/PORT/PASSWORD on the 14330 container → 6-done
