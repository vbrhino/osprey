---
id: R-09
title: UAT: filter, sort, two connections, Redis
type: build
complexity: standard
depends_on: [R-08, R-25, R-26]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As the owner, I want the main daily flows covered by business scenarios, so that a change that breaks them shows before I use the app.

## Scope

- `tests/uat/sql.rs`, new `tests/uat/redis.rs`

## Out of scope

- Elasticsearch scenarios
- any `src/` change

## Acceptance criteria

- [x] `filtering_orders_of_one_customer`: table tab `orders`, header menu of `customer_id` → `Filter on column`, type `42`, Enter → the editor SQL contains `WHERE [customer_id] = 42` and the status shows 25 rows
- [x] `sorting_orders_newest_first`: click header `ordered_at` twice → editor SQL ends in `ORDER BY [ordered_at] DESC;` and the first visible `ordered_at` value is `2026-11-09` or later
- [x] `two_connections_side_by_side`: open `Demo tst` and `Demo prod`, a tab on each; switching tabs switches the connection bar between `tst` and `prod`
- [x] `a_redis_customer_opens_as_fields_and_values`: profile `Cache` (Redis, read-only, `shop:*` seeded): expand `shop` → `customer`, click `1` → the grid shows columns `field`, `value` and a row `name`
- [x] `a_read_only_cache_refuses_a_set`: run `SET shop:config:feature:dark off` → refused; `GET shop:config:feature:dark` still shows `on`
- [x] every scenario leaves screenshots; report the green run

## Artifacts

- brief (= plan): `.kanban/briefs/R-09.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/R-09-*.md`

## Log

- 2026-11-11 `1-requirement` — card written from the user's fourth request (Elasticsearch engine, modularity review, performance suite, UAT suite).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 11:55 kanban-flow: implement on local
- 2026-11-11 12:15 kanban-flow: STOPPED for the overseer: implement ended rc=4 (blocked)
- 2026-11-11 overseer: block accepted: product bug (SQL type names) → R-25; pill without accessible name → R-26; R-09 resumes after both (four scenarios already green).
- 2026-11-11 14:31 kanban-flow: implement on local
- 2026-11-11 14:47 kanban-flow: STOPPED for the overseer: implement ended rc=4 (blocked)
- 2026-11-11 overseer: block resolved by R-25/R-26 on build; worktree brought up to build; 7/7 UAT green. Merged by hand.
- 2026-11-11 14:50 overseer: functional accept — 7/7 UAT green incl. filter on customer 42 (25 rows) → 6-done
