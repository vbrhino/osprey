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

KANBAN-DONE R-05
