# A-03 implement — round 2 (test-coverage findings)

No production code changed in this round; only tests.

## Changed

- `tests/live.rs`
  - New constants `LOST` and `HEALTH_LOST`.
  - The loss assertions now use `ends_with(LOST)` instead of `contains("reconnecting")`, in the AC1 test, the explorer test and `break_and_expect_lost`.
  - New tests:
    - `a_health_poll_marks_a_dropped_connection_lost_without_reopening_it`: the first poll ends with `LOST`, the second says `the connection was lost`, nothing else arrives, and after revive the run gets `Connected` … `QueryDone`.
    - `a_database_switch_on_a_dropped_connection_marks_it_lost`: covers the `UseDatabase` loss branch.
    - `disconnecting_a_lost_connection_does_not_reopen_it`: lost, then `Disconnect`, then revive; the next run gets only `not connected`.
- `tests/live_redis.rs`
  - Same constants, and the AC2 assertion uses `ends_with(LOST)`.
  - New tests:
    - `a_scan_on_a_dropped_connection_marks_it_lost_and_the_next_scan_reopens_it`: `ScanFailed` ends with `LOST`; after revive the scan gets `Connected`, `ContextChanged`, `KeysScanned`.
    - `a_health_poll_marks_a_dropped_connection_lost_without_reopening_it`
    - `disconnecting_a_lost_connection_does_not_reopen_it`
- `src/ui/app/tests/redis.rs`
  - New test `a_reopened_redis_connection_scans_its_key_tree_again`: a second `Connected` drops the old keys and the tree scans again.
  - Mutation check: with `link.keys.reset()` commented out in `src/ui/app.rs`, the test fails. `app.rs` was restored with `git checkout`.

## Verification

- `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: exit 0. Lib: 1049 passed, 5 ignored; every other suite green; no warnings.
- Live, with the env prefix from the brief, `--ignored --test-threads=1`:
  - `--test live`: 56 passed
  - `--test live_redis`: 22 passed

## Left open

- Minor finding not addressed: the Redis reopen fallback, where the server refuses `SELECT <n>` and the worker lands in the profile's db, has no test. The scratch server cannot be made to refuse an index it accepted a moment earlier without changing its config, which the tests do not own.
- Unchanged from r1:
  - There is no new `Event`. "reconnecting" travels in the failure message, and the reason for a failed reopen travels in the command's own failure event before `Disconnected`.
  - When a failed reopen is triggered by `Explore`, `UseDatabase`, `Definition`, `LoadCatalog` (SQL) or `Scan` (Redis), the reason is shown nowhere after `Disconnected` closes the link. Fixing that needs `src/ui/app.rs`, which is outside the boundaries.

KANBAN-DONE A-03
