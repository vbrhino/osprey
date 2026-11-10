---
id: P-19
title: Parse showplan XML into a plan tree
type: build
complexity: standard
depends_on: [P-01]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user, I want the server's showplan XML as a tree of operators with rows and costs, so that a plan can be read in the app.

## Scope

- `src/model/plan.rs`: `PlanNode`, `Plan`, `parse_showplan`, tests with real showplan fixtures

## Out of scope

- drawing (P-20)

## Acceptance criteria

- [x] one `Plan` per `StmtSimple`: `statement` = `StatementText`, `total_cost` = `StatementSubTreeCost`
- [x] a `RelOp` becomes a node: `PhysicalOp`, `LogicalOp`, `EstimateRows`, `EstimatedTotalSubtreeCost`; `own_cost` = subtree cost minus the children's subtree costs (never below 0); children = the nearest `RelOp` descendants
- [x] `object` from the first `Object` child (`[Database].[Schema].[Table].[Index]`, absent parts left out)
- [x] actual plans: `actual_rows` = sum of `ActualRows` over `RunTimeCountersPerThread`
- [x] `Warnings` children become strings (element names, e.g. `NoJoinPredicate`, `PlanAffectingConvert`)
- [x] the namespace `http://schemas.microsoft.com/sqlserver/2004/07/showplan` is matched by local name; invalid XML → `Err`

## Artifacts

- brief (= plan): `.kanban/briefs/P-19.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/P-19-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's second feedback round (single-use read-only override, confirm before write per database, cancel, completion, quick search, cell viewer, export/copy, tabs and pinned results, execution plans, definitions, AI via a configured command).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 11:59 kanban-flow: implement on local
- 2026-11-10 13:17 kanban-flow: implement on local
- 2026-11-10 13:41 kanban-flow: STOPPED for the overseer: implement ended rc=1 (no report)
- 2026-11-10 14:48 overseer: back to 4-implement; implement ended rc=1 at worker start (no session, no ledger row): infra, retry
- 2026-11-10 15:20 kanban-flow: implement on local
- 2026-11-10 15:50 kanban-flow: STOPPED for the overseer: no convergence after 3 rounds (test-coverage)
- 2026-11-10 15:59 overseer: back to 4-implement; final round with trimmed findings (rest overruled, see brief)
- 2026-11-10 15:59 kanban-flow: implement on local
- 2026-11-10 16:03 kanban-flow: facets accept after 1 round(s) on local; merged; functional review: overseer
- 2026-11-10 16:42 overseer: functional accept — plan parser: nested RelOp levels and empty statements now pinned; unit tests green → 6-done
