---
id: Q-01
title: Pin the redis crate
type: build
complexity: mechanical
depends_on: []
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As the developer, I want the Redis client pinned, so that the Redis cards build on it.

## Scope

- `Cargo.toml`: one line

## Out of scope

- any code

## Acceptance criteria

- [x] `[dependencies]` gains exactly the line of the brief; `cargo build`, clippy, fmt and `cargo test -q` are green
- [x] `cargo tree -d -e normal` shows no second `rustls` major version brought in by redis (paste its rustls lines in the report)

## Artifacts

- brief (= plan): `.kanban/briefs/Q-01.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/Q-01-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's third feedback round (table click opens rows, sort, filter, nicer UI with pills, IntelliJ-style connections tree, Redis as a datasource).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 22:09 kanban-flow: implement on local
- 2026-11-10 22:13 kanban-flow: facets accept after 1 round(s) on local; merged; functional review: overseer
- 2026-11-11 03:42 overseer: functional accept — one rustls (0.23.46), no duplicate major → 6-done
