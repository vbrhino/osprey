# Review brief R-05 — facet: architecture

You review ONE facet of card R-05. You do not fix anything; you do not commit.

## The card
## Story

As a tester, I want one command that loads the demo shop data into the local SQL Server, Redis and Elasticsearch, so that UAT scenarios run on known data.

## Scope

- new `tests/fixtures/demo_shop.sql` (copied from the overseer's file)
- new `examples/seed_fixtures.rs`

## Out of scope

- UAT scenarios (R-08)
- any `src/` change

## Acceptance criteria

- [ ] `tests/fixtures/demo_shop.sql` is a copy of `/private/tmp/claude-501/-Users-rhino-Work/4065dc88-11c0-4c3b-ac46-d61924799dde/scratchpad/demo.sql`
- [ ] `seed_fixtures` seeds each engine whose env vars are set (`MSSQL_TEST_*`, `REDIS_TEST_*`, `ES_TEST_*`) and says which it skipped
- [ ] a pure `fn check_target(host: &str, port: u16) -> Result<(), String>` refuses a host other than `127.0.0.1`, `localhost`, `::1` and port 1433; on a refusal the program exits 2 naming the env var, before connecting to anything; the report shows `MSSQL_TEST_PORT=1433 cargo run --example seed_fixtures` exiting 2
- [ ] SQL: runs the file's batches (split with `mssql_ui::sql::batch`) through tiberius on `MSSQL_TEST_*`; result: `demo_shop` with 2000 customers, 8 products, 50 000 orders
- [ ] Redis: deletes keys matching `shop:*` (SCAN, never FLUSH*), then loads: hashes `shop:customer:1..50` (name, city), list `shop:cart:7` (3 SKUs), zset `shop:leaderboard` (5 members), set `shop:sessions` (3), string `shop:config:feature:dark` = `on`
- [ ] Elasticsearch (ureq, basic auth `elastic`): deletes then creates `shop-customers` (2000 docs: name, city, vip, since) and `shop-orders-2026` (20 000 docs: customer_id, total, status keyword, created date, nested lines {sku, qty}) with an explicit mapping, alias `shop-orders`; deterministic data (own small LCG); `_bulk` in chunks of 2000 with `refresh=true`
- [ ] running it twice gives the same counts (report them)


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. The card fills the file(s) `architecture.md`
assigns to it and implements the exact public signatures listed there; nothing else changes (no other
module, no `Cargo.toml`, no `lib.rs`/`mod.rs` beyond what the card names). Threading rules hold: the UI
never blocks, the DB thread owns the client, channels are `std::sync::mpsc`. Over-engineering (extra
abstractions, traits, generics nobody needs) is a finding as much as a gap.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
