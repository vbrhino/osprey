---
id: Y-49
title: UAT SQL scenarios follow the new object tree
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

As the owner, I want the UAT scenarios green again, so that they keep proving the app on the seeded data after the tree redesign (Y-20 glyph labels, Y-24 no `Databases` row, Y-25 no `Tables` header).

## Scope

- `tests/uat/sql.rs` (and `tests/uat/support.rs` if a helper helps): open `demo_shop` and `orders` the way the tree draws them now (labels with their kind glyph, tables directly under the schema in the grouped view)
- a helper that finds a tree row by its name whatever glyph precedes it, so a later glyph change does not break the scenarios again

## Out of scope

- app code; the other UAT files unless they fail the same way

## Acceptance criteria

- [x] `cargo test --test uat -- --ignored --test-threads 1` with the MSSQL/Redis/ES env of the working rules: all scenarios pass (today 3 fail: `browsing_a_table_shows_its_first_thousand_rows`, `filtering_orders_of_one_customer`, `sorting_orders_newest_first`, `No nodes found matching the query`)
- [x] screenshots under `target/uat/<scenario>/` still written for every step

## Artifacts

- brief (= plan): `.kanban/briefs/Y-49.md`

## Log

- 2026-11-17 `1-requirement` — found by the Y-41 worker and confirmed by the overseer: the UAT suite runs `--ignored`, outside verify, so the tree redesign broke it unnoticed.
- 2026-11-17 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-17 `3-review-plan` — accept.
- 2026-11-17 11:53 kanban-flow: implement on local
- 2026-11-17 12:03 kanban-flow: facets accept after 1 round(s) on local; merged; functional review: overseer
- 2026-11-17 12:04 overseer: functional accept — functional accept: UAT finds tree rows by name behind their kind glyph; full UAT suite 14/14 green on build against the local servers. → 6-done
