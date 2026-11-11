# R-05 implement r2

## Changed (`examples/seed_fixtures.rs` only)
- Review fixes:
  - `Target` doc corrected.
  - `Engine` enum replaces `&str` dispatch.
  - `Method` enum replaces the stringly-typed ES method.
  - ES URL brackets an IPv6 host (`es_url`).
  - The SQL count propagates a failed column read instead of printing -1.
  - The Redis count uses SCAN instead of KEYS.
  - `_bulk` body built with `push_str`.
  - `ok_or_else` for the ES count.
- Testability:
  - `target(prefix, &lookup)` and `resolve_targets(&lookup)` take an env lookup, so refusals are tested without touching the process env.
  - `customer_docs()` and `order_docs()` are pure and deterministic. They use separate LCG seeds, so the document values differ from r1; the counts are unchanged.
- Tests (8, replacing 2):
  - tunnel port refused on every loopback host, with the port in the message
  - only loopback hosts accepted
  - refusal names the right variable (`_PORT` for 1433, `_HOST` for a remote host)
  - unset port skips; bad port and missing password refuse
  - `resolve_targets` refuses the whole lookup if any engine is bad
  - IPv6 ES URL bracketed
  - ES documents: counts, determinism, field shapes
  - the demo script splits into 9 batches

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green.
`cargo test --example seed_fixtures` — 8 passed.

## Live (two runs, identical output)
- MSSQL: demo_shop 2000 customers, 8 products, 50000 orders
- REDIS: 54 `shop:*` keys
- ES: shop-customers 2000, shop-orders 20000
- `MSSQL_TEST_PORT=1433 cargo run --example seed_fixtures` → `refused: MSSQL_TEST_PORT: port 1433 is a tunnel to a real server`, exit 2.

## Open
- Example tests run only with `--example seed_fixtures`. `cargo test` skips them because `Cargo.toml` has no `[[example]] test = true` entry for `seed_fixtures` (off-limits for this card). The overseer can add it.
- Hand-written base64 kept: no dependency allowed, and it is only checked by the live run.
- Redis dataset is checked only by the live run.

KANBAN-DONE R-05
