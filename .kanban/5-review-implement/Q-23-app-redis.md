---
id: Q-23
title: App: Redis connections
type: build
complexity: hard
depends_on: [Q-17, Q-22]
reviews:
  architecture: pending
  code-guidelines: pending
  functional: pending
  test-coverage: pending
---

## Story

As a user, I want Redis profiles next to my SQL Server profiles, browsing keys and running commands in tabs, so that one tool covers both.

## Scope

- `src/ui/link.rs`: `Backend::Kv(KvHandle)`, `Link.keys`
- `src/ui/app/**`: connect, run, cancel and tree for Redis links
- `src/ui/conn_tree.rs`: key tree under an open Redis profile

## Out of scope

- AI, Explain, completion, palette for Redis (shown disabled with a tooltip)

## Acceptance criteria

- [ ] connecting a Redis profile spawns `kv::worker` (injected spawner in tests) and sends `KvCommand::Connect(KvConfig::from_conn(..))`; a bad database index shows the error in the tree
- [ ] Run in a tab bound to a Redis profile sends `KvCommand::Execute` through the same run gate (the classifier for `decide` is `kv::readonly` on each line: a refused line on a read-only profile opens the override dialog; confirm-before-write as for SQL) — tested
- [ ] the tree shows the key tree under an open Redis profile; `Open(key)` → `tabs.open_key(p, key)` with `view_command(key, type)` and runs it
- [ ] Explain, the AI request buttons, completion and Ctrl+P are disabled for Redis tabs
- [ ] history records Redis commands under the Redis `DbKey`
- [ ] a live check by the overseer: connect to 127.0.0.1:16379, browse, open a hash key, run `GET` and refuse `SET` on a read-only profile

## Artifacts

- brief (= plan): `.kanban/briefs/Q-23.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/Q-23-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's third feedback round (table click opens rows, sort, filter, nicer UI with pills, IntelliJ-style connections tree, Redis as a datasource).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 07:13 kanban-flow: implement on local
- 2026-11-11 07:38 kanban-flow: facets accept after 3 round(s) on local; merged; functional review: overseer
- 2026-11-11 overseer: code-level functional review ok (851 unit, 43 live SQL, 16 live Redis green); waits for the live GUI check with the user (AC 6).
