# Review brief R-05 — facet: test-coverage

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

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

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

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
