# R-05 — Business fixtures and their seeder

You implement card R-05 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/R-05-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
`MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!' cargo run --example seed_fixtures`
loads the business demo data. UAT scenarios (later cards) rely on these exact names and counts.

## Constraints
- Test servers on this machine: SQL Server 127.0.0.1:14330, Redis 127.0.0.1:16379, Elasticsearch 127.0.0.1:19200.
Never use port 1433 (a tunnel to a client's server), 6379 or 9200.
- tiberius usage: mirror `src/db/worker.rs` (connect with `Config`, `trust_cert`, `simple_query`), on a
  current-thread tokio runtime. Redis: `redis` crate sync API as in `src/kv/worker.rs`. ES: `ureq 3.4.3`
  (API: `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ureq-3.4.3/src/lib.rs`), `Authorization: Basic …` built by hand (base64: write a
  10-line encoder; no new dependency).
- The SQL file uses `GO` separators; `mssql_ui::sql::batch` splits them.

## Working rules
- Each session has 25 minutes. Commit after every step that compiles (`git add -A && git commit -m "<id>: <step>"`),
  so the next session continues from there.
- Edit files with your edit/write tool, never with a long heredoc in bash (that call can hang).

## Boundaries
`tests/fixtures/demo_shop.sql`, `examples/seed_fixtures.rs`. No `src/` change, no `Cargo.toml` change.

## Acceptance criteria
- [ ] `tests/fixtures/demo_shop.sql` is a copy of `/private/tmp/claude-501/-Users-rhino-Work/4065dc88-11c0-4c3b-ac46-d61924799dde/scratchpad/demo.sql`
- [ ] `seed_fixtures` seeds each engine whose env vars are set (`MSSQL_TEST_*`, `REDIS_TEST_*`, `ES_TEST_*`) and says which it skipped
- [ ] a pure `fn check_target(host: &str, port: u16) -> Result<(), String>` refuses a host other than `127.0.0.1`, `localhost`, `::1` and port 1433; on a refusal the program exits 2 naming the env var, before connecting to anything; the report shows `MSSQL_TEST_PORT=1433 cargo run --example seed_fixtures` exiting 2
- [ ] SQL: runs the file's batches (split with `mssql_ui::sql::batch`) through tiberius on `MSSQL_TEST_*`; result: `demo_shop` with 2000 customers, 8 products, 50 000 orders
- [ ] Redis: deletes keys matching `shop:*` (SCAN, never FLUSH*), then loads: hashes `shop:customer:1..50` (name, city), list `shop:cart:7` (3 SKUs), zset `shop:leaderboard` (5 members), set `shop:sessions` (3), string `shop:config:feature:dark` = `on`
- [ ] Elasticsearch (ureq, basic auth `elastic`): deletes then creates `shop-customers` (2000 docs: name, city, vip, since) and `shop-orders-2026` (20 000 docs: customer_id, total, status keyword, created date, nested lines {sku, qty}) with an explicit mapping, alias `shop-orders`; deterministic data (own small LCG); `_bulk` in chunks of 2000 with `refresh=true`
- [ ] running it twice gives the same counts (report them)

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.
- Never put a real hostname, user or password in code or tests: use `example.test`, `sa`, `secret`.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).
Never connect to a server on port 1433: on this machine it is a tunnel to a client's server.


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
# R-05 review — test-coverage (r1)

Checked: `git diff build...HEAD`; verify log green (851 passed; 2 new example tests pass). `demo_shop.sql` is byte-identical to the overseer's file (cmp).

## Findings

1. examples/seed_fixtures.rs:68-95 — `target()` is untested. It carries the criterion "exits 2 naming the env var, before connecting": unset port → `None`, unparsable port → error, host var vs port var chosen for the message (`MSSQL_TEST_HOST` for a bad host, `MSSQL_TEST_PORT` for 1433), missing password → error. A swapped `var` branch, or a refusal that names the wrong variable, passes both existing tests. Fix: split the env lookup from the pure part (take a `Fn(&str) -> Option<String>` lookup) and assert the named variable for the 1433 case and the bad-host case.
2. examples/seed_fixtures.rs:109-121 — the "exit 2 before connecting to anything" ordering is untested. `main` validates all three targets before seeding any. If seeding moved inside the loop, a bad `ES_TEST_HOST` would still be reached after SQL had been wiped, and no test would fail. Cover it by extracting a `resolve_targets` fn and testing it, or add a process-level test (`MSSQL_TEST_PORT=1433` → status 2, no network).
3. examples/seed_fixtures.rs:351-440 — document generation is inline in `seed_es` and untestable without a live ES. Criteria with no test: 2000 customers / 20 000 orders, deterministic data ("own small LCG", same output twice), `lines` shape `{sku, qty}`, `status` in the set, date format. A changed seed or modulus would silently break "same counts / same data" with no failing test. Fix: extract `customer_docs()` / `order_docs()` as pure fns; assert counts, same output on two calls, and field shapes.
4. examples/seed_fixtures.rs:99-106 — `Lcg::below` has no test (determinism, `< bound`). Minor on its own; covered by finding 3 once the generators are extracted.
5. examples/seed_fixtures.rs:197-270 — the Redis dataset (hashes 1..50, cart 3 SKUs, leaderboard 5, sessions 3, `shop:config:feature:dark`=`on`) and the SCAN-not-FLUSH rule are untestable as written. They are covered only by the manual run. Acceptable if the report shows the counts, but extracting the key/value plan as data would let a test pin the counts and the `shop:` prefix.
6. SQL batch splitting / the 2000 / 8 / 50 000 counts — no test that `mssql_ui::sql::batch` on `demo_shop.sql` yields the expected batch count. A fixture edit that breaks the split fails only at run time. Optional: one test over the file.
7. Existing test `check_target_refuses_the_tunnel_port` (:454) checks only `is_err()` for `127.0.0.1`. The criterion says "port 1433 whatever the host" — `localhost` / `::1` with 1433 are not asserted, nor that the message names the port. Weak; assert both and the text.

Running twice (idempotent counts) and per-engine "skipped" output are live-run criteria. They are not unit-testable here, so cover them with the report's live evidence. Not counted as findings.




