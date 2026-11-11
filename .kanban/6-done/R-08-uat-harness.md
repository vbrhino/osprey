---
id: R-08
title: UAT: harness and first business scenarios
type: build
complexity: hard
tier: opus
depends_on: [R-02, R-03, R-05, R-06]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As the owner, I want business scenarios that drive the real app like a user does and leave screenshots, so that I can see the product works end to end without clicking it myself.

## Scope

- new `tests/uat/main.rs` (test crate `uat`), `tests/uat/support.rs`, `tests/uat/sql.rs`

## Out of scope

- filter/sort/Redis scenarios (R-09)
- any `src/` change

## Acceptance criteria

- [x] `support.rs`: `Uat::start(scenario, profiles)` opens a temporary store file (unique dir under `std::env::temp_dir()`, removed on drop), saves the profiles, gives passwords through a `Keychain` whose `password` fn reads a static map filled by `start` (from `MSSQL_TEST_PASSWORD` / `REDIS_TEST_PASSWORD`), never the OS keychain; builds the harness with `App::with_env`
- [x] `support.rs` helpers: `click(label)`, `right_click(label)`, `type_text(text)`, `key(egui::Key)`, `wait_for(text, timeout)` (steps the harness with short sleeps until a node's label or value contains `text`; panics with the visible texts on timeout), `sees(text) -> bool`, `shot(step)` (renders with wgpu to `target/uat/<scenario>/<nn>-<step>.png`)
- [x] every scenario is `#[ignore]`, returns early when `MSSQL_TEST_PORT` is unset, and refuses port 1433
- [x] scenario `browsing_a_table_shows_its_first_thousand_rows`: connect profile `Demo tst` (tst, read-write, `demo_shop`), open `demo_shop` → `sales` → click `orders`; the status shows 1000 rows; a cell of column `status` is visible; screenshots at each step
- [x] scenario `a_read_only_production_profile_refuses_a_delete`: profile `Demo prod` (prod, read-only): run `DELETE FROM sales.orders WHERE id = 1`; the app shows the read-only refusal and sends nothing; then `SELECT COUNT(*) AS n FROM sales.orders WHERE id = 1` shows `1`
- [x] the report lists the run of both scenarios green with the seeded containers (run R-05's seeder first) and the screenshot paths

## Artifacts

- brief (= plan): `.kanban/briefs/R-08.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/R-08-*.md`

## Log

- 2026-11-11 `1-requirement` — card written from the user's fourth request (Elasticsearch engine, modularity review, performance suite, UAT suite).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 overseer: tier pinned to opus (owner: Claude takes what the local model is not expected to do).
- 2026-11-11 11:45 kanban-flow: implement on opus
- 2026-11-11 11:55 kanban-flow: facets accept after 1 round(s) on opus; merged; functional review: overseer
- 2026-11-11 13:06 overseer: functional accept — ran it: 2 scenarios green with screenshots in target/uat/ → 6-done
