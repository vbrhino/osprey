---
id: Y-46
title: Elasticsearch view kept per index
type: build
complexity: standard
depends_on: [Y-45]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user who returns to the same index, I want the columns, filters and sort I chose kept, so that the index opens the way I left it.

## Scope

- a store migration (next number): `index_views (server_name, index_name, view_json, updated_at)`, PK (server, index)
- the index tab saves hidden/ordered columns, filters and sort on change (debounced 1 s); opening the index restores them
- `Reset view` in the tab's menu deletes the row and opens the default

## Out of scope

- sharing views
- views for SQL tables

## Acceptance criteria

- [x] store test: a view round-trips; the migration on a file of the previous version keeps its rows
- [x] kittest: hide `customer_id`, filter `status = paid`, close and reopen the index: both are back
- [x] kittest: `Reset view` shows every column and no filter
- [x] a store write that fails does not stop the tab (said where favourites say theirs)

## Artifacts

- brief (= plan): `.kanban/briefs/Y-46.md`
- design: `.kanban/architecture.md` (section "Middle panel")
- renders: https://claude.ai/artifact/KuFBX2pwuprEaj9xB4C8rR
- reports: `.kanban/reports/Y-46-*.md`

## Log

- 2026-11-16 `1-requirement` — owner 2026-11-16 after the middle-panel options page (renders at claude.ai/artifact/KuFBX2pwuprEaj9xB4C8rR): "R:A S:B P:A + RX1 RX2 RX3 SX3 PX2".
- 2026-11-16 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-16 `3-review-plan` — accept.
- 2026-11-17 13:48 kanban-flow: implement on local
- 2026-11-17 14:26 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-17 14:41 overseer: functional accept — functional accept: migration 11 index_views per (server, index); hidden/ordered columns, filters and sort saved debounced 1 s and restored on reopen; Reset view; a refusing store keeps the tab working and retries; 1995 unit green. → 6-done
