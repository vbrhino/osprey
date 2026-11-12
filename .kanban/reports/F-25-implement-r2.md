# F-25 implement r2 (rework: test-coverage findings, minor review cleanups)

## Changed
- `tests/live_redis.rs`: cancel test now raises the flag only after the first SCAN went out (no race with the worker's flag reset) and asserts fewer than 10 000 `MEMORY USAGE` calls afterwards; new live tests: sample smaller than keyspace says "N of <dbsize> keys" + "extrapolated" and `INFO commandstats` shows SCAN grew and KEYS did not; analysis on a dropped connection marks it lost and the next one reopens; ranks-first test checks TTL "none" vs seconds and the no-TTL table; cleanup runs before the asserts.
- `src/kv/memory.rs`: tests for per-type sums and scaling, namespace extrapolated columns, 20-row cap, empty sample, summary rows.
- `src/kv/worker.rs`: `HashSet` imported at top; `usage_of` borrows replies (`from_redis_value_ref`, no clones); unit test for `usage_of` (nil, `none`, TTL -1/-2).
- `src/ui/app/tests/redis.rs`: Analyse on a busy connection and on a SQL connection sends nothing.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (1200 unit tests).
Live (port 16379): the 4 analysis tests pass.

## Open (not done, outside boundaries or minor)
- Architecture note: `Kind::Redis` compared in `view.rs`/`run.rs` instead of a `Caps` flag; `Caps` lives in `src/engine/`, outside this card's boundaries.
- `memory::table` repeats `reply::columns`; `report_sets` repeats the Execute send pair; `group` allocates a String per key. Left as is.

KANBAN-DONE F-25
