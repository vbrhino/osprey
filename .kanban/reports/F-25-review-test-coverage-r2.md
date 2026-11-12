# F-25 review — test-coverage (r2)

Re-review of the r1 findings against `acdf907`. `cargo test -q` passes (1200 unit tests) and clippy is clean. The `#[ignore]` live tests were not run, so I read them statically.

## r1 findings

1. Cancel test: mostly fixed.
   - The flag now goes up only after the first SCAN is seen, via `calls("scan")`, so the reset in `handle()` no longer races it.
   - It asserts `cancelled` and that fewer than 10 000 keys were weighed.
   - Residual, not blocking: the seed is 12 000 keys and the sample 10 000, so the cancel lands in the SCAN loop and 0 keys are weighed. Each of the two cancel checks (per SCAN round, per pipeline) covers for the other, so removing one alone is not caught. Removing both fails the test. `asked < 10_000` is loose.
2. `KEYS *`: fixed. The live test compares `cmdstat_keys` calls before and after, and requires `cmdstat_scan` to grow.
3. Sample size and extrapolation: fixed.
   - The live test asserts `"10 of {size} keys"` and "extrapolated" with a sample of 10.
   - The sample cap is covered by the same assertion.
4. `usage_of`: fixed. The unit test covers TTL -1 → `None`, TTL -2, `none` type, nil bytes, and a normal TTL.
   - The live test also checks that `none` and the TTL seconds appear.
5. Aggregation gaps: fixed. New unit tests cover `by_type`, namespace scaling, the 20-row cap on tables 2, 3 and 4, the empty sample, and the summary rows.
6. UI and revival: fixed.
   - `analyse` sends nothing on a busy connection or on a SQL connection.
   - A live proxy test covers `failure_of` and `reopens` for `Analyse`: the lost connection is marked, then reopened.
   - The "blocked tab" guard has no dedicated test. Non-blocking.
7. Cleanup order: fixed. `unseed` and `clear` now run before the asserts.

## New defects from the fixes

None found. The helpers `calls`, `dbsize`, `tables`, `KillableProxy`, `through`, `LOST` and `failure` all exist.

VERDICT: accept

KANBAN-DONE F-25
