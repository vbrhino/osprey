# R-05 implement r1

## Changed
- `tests/fixtures/demo_shop.sql` — copy of the overseer's demo.sql
- `examples/seed_fixtures.rs` — seeder: SQL (tiberius, `split_batches`), Redis (SCAN+UNLINK `shop:*`, then load), ES (ureq, hand-made basic auth, delete/create/alias, `_bulk` 2000 + `refresh=true`, own LCG)
- `check_target(host, port)` pure; every engine target is checked before any connect. An engine is seeded when its `_TEST_PORT` is set, else reported as skipped.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green.

## Results
- Seed run twice, identical output:
  - MSSQL: demo_shop 2000 customers, 8 products, 50000 orders
  - REDIS: 54 `shop:*` keys (50 hashes + cart, leaderboard, sessions, config)
  - ES: shop-customers 2000, shop-orders (alias) 20000
- `MSSQL_TEST_PORT=1433 cargo run --example seed_fixtures` → `refused: MSSQL_TEST_PORT: port 1433 is a tunnel to a real server`, exit 2.
- No env set → all three skipped, exit 0.

## Open
- Example tests (2, on `check_target`) don't run under plain `cargo test` (no `[[example]] test = true`; Cargo.toml off-limits). They pass with `cargo test --example seed_fixtures`.

KANBAN-DONE R-05
