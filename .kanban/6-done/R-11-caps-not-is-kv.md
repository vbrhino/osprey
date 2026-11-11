---
id: R-11
title: Ask caps, not is_kv
type: build
complexity: standard
depends_on: [R-10]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As the developer, I want the app to ask what an engine can do, so that a third engine never falls into the SQL Server branches.

## Scope

- `src/ui/link.rs`, `src/ui/app/**`, `src/ui/app.rs`: every `is_kv()` / `tab_is_kv()` call

## Out of scope

- Backend verbs (R-12)
- new behaviour

## Acceptance criteria

- [x] `grep -rn 'is_kv' src` is empty; `Link::kind()` and an app helper `tab_caps() -> Caps` (the active tab's link kind, Mssql caps when no link) exist
- [x] each former branch asks the matching cap (explain, ai, completion, palette, databases, catalog, table_tabs) or, where it sends an engine-specific command, matches on `Backend` in `ui/link.rs`
- [x] behaviour unchanged: all existing tests pass by name and count

## Artifacts

- brief (= plan): `.kanban/briefs/R-11.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/R-11-*.md`

## Log

- 2026-11-11 `1-requirement` — card written from the user's fourth request (Elasticsearch engine, modularity review, performance suite, UAT suite).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 12:31 kanban-flow: implement on local
- 2026-11-11 14:07 kanban-flow: implement on local
- 2026-11-11 14:14 kanban-flow: STOPPED for the overseer: no convergence after 3 rounds (architecture)
- 2026-11-11 overseer: overrule the r3 architecture findings: conn_tree.rs is outside this card's boundary (tree choice → Z-03/R-19), the `Kind::Redis => kv, _ => sql` wildcards are R-12's scope; the rework sessions made no commits. Merged by hand; build green.
- 2026-11-11 14:50 overseer: functional accept — is_kv gone; overrule noted → 6-done
