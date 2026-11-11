# R-05 review — test-coverage (r2)

Re-review of r1 findings at f043a4c. `cargo test -q --example seed_fixtures`: 8 passed.

| r1 | status |
|----|--------|
| 1 `target()` untested | fixed — env lookup injected; tests assert `MSSQL_TEST_PORT:` / `ES_TEST_HOST:` / `REDIS_TEST_PASSWORD:` prefixes, skip on unset port, bad port |
| 2 exit-2-before-seeding ordering | fixed — `resolve_targets` tested: a valid MSSQL plus a bad ES host fails the whole lookup |
| 3 ES generators | fixed — `customer_docs`/`order_docs` extracted; counts, determinism, status set, lines 1..3, sku/qty types |
| 4 Lcg | covered via determinism test |
| 5 Redis plan | not addressed; live-run only, accepted in r1 as non-blocking |
| 6 SQL batches | fixed — `demo_script_splits_into_its_batches` pins 9 |
| 7 weak tunnel-port test | fixed — all loopback hosts, message contains 1433 |

New defects from the fix: none seen. The new `es_url` IPv6 test pins the bracketing.

VERDICT: accept

KANBAN-DONE R-05
