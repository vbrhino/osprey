---
id: R-05
title: Business fixtures and their seeder
type: build
complexity: standard
depends_on: [R-02]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a tester, I want one command that loads the demo shop data into the local SQL Server, Redis and Elasticsearch, so that UAT scenarios run on known data.

## Scope

- new `tests/fixtures/demo_shop.sql` (copied from the overseer's file)
- new `examples/seed_fixtures.rs`

## Out of scope

- UAT scenarios (R-08)
- any `src/` change

## Acceptance criteria

- [x] `tests/fixtures/demo_shop.sql` is a copy of `/private/tmp/claude-501/-Users-rhino-Work/4065dc88-11c0-4c3b-ac46-d61924799dde/scratchpad/demo.sql`
- [x] `seed_fixtures` seeds each engine whose env vars are set (`MSSQL_TEST_*`, `REDIS_TEST_*`, `ES_TEST_*`) and says which it skipped
- [x] a pure `fn check_target(host: &str, port: u16) -> Result<(), String>` refuses a host other than `127.0.0.1`, `localhost`, `::1` and port 1433; on a refusal the program exits 2 naming the env var, before connecting to anything; the report shows `MSSQL_TEST_PORT=1433 cargo run --example seed_fixtures` exiting 2
- [x] SQL: runs the file's batches (split with `mssql_ui::sql::batch`) through tiberius on `MSSQL_TEST_*`; result: `demo_shop` with 2000 customers, 8 products, 50 000 orders
- [x] Redis: deletes keys matching `shop:*` (SCAN, never FLUSH*), then loads: hashes `shop:customer:1..50` (name, city), list `shop:cart:7` (3 SKUs), zset `shop:leaderboard` (5 members), set `shop:sessions` (3), string `shop:config:feature:dark` = `on`
- [x] Elasticsearch (ureq, basic auth `elastic`): deletes then creates `shop-customers` (2000 docs: name, city, vip, since) and `shop-orders-2026` (20 000 docs: customer_id, total, status keyword, created date, nested lines {sku, qty}) with an explicit mapping, alias `shop-orders`; deterministic data (own small LCG); `_bulk` in chunks of 2000 with `refresh=true`
- [x] running it twice gives the same counts (report them)

## Artifacts

- brief (= plan): `.kanban/briefs/R-05.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/R-05-*.md`

## Log

- 2026-11-11 `1-requirement` — card written from the user's fourth request (Elasticsearch engine, modularity review, performance suite, UAT suite).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 10:13 kanban-flow: implement on local
- 2026-11-11 10:20 kanban-flow: facets accept after 2 round(s) on sonnet; merged; functional review: overseer
- 2026-11-11 11:11 overseer: functional accept — ran it: guard refuses 1433 with exit 2; seeded SQL 2000/8/50000, Redis 54 keys, ES 2000/20000 → 6-done
