# A-03 review — test-coverage — round 2

Scope: `git diff build...HEAD`. `cargo test -q` green (lib 1049 passed). Live suites not rerun here; the implement-r2 report says live 56/56 and live_redis 22/22.

## r1 findings

| r1 finding | Status | Test |
|---|---|---|
| Health on a dead or lost connection | resolved | `tests/live.rs`, `tests/live_redis.rs`: `a_health_poll_marks_a_dropped_connection_lost_without_reopening_it`. The second poll must answer `HealthFailed`, so a poll that reopens (it would send `Disconnected`) fails the test. |
| Redis scan loss and reopen | resolved | `tests/live_redis.rs`: `a_scan_on_a_dropped_connection_marks_it_lost_and_the_next_scan_reopens_it`, which checks the exact event order. |
| Disconnect while lost | resolved | `disconnecting_a_lost_connection_does_not_reopen_it` in both suites. Any `Connected` after the revive fails the slice match. |
| SQL `USE` loss path | resolved | `tests/live.rs`: `a_database_switch_on_a_dropped_connection_marks_it_lost` |
| Redis key tree reload | resolved | `src/ui/app/tests/redis.rs`: `a_reopened_redis_connection_scans_its_key_tree_again`. A mutation check (removing `link.keys.reset()`) makes it fail, per the implement-r2 report. |
| Weak `contains("reconnecting")` | resolved | Every loss assertion now uses `ends_with(LOST)`. |
| Redis `SELECT <n>` fallback (minor) | open, accepted | The scratch server cannot be made to refuse an index it accepted a moment earlier without changing its config, which the tests do not own. Low risk. |

## Findings

None that block.

VERDICT: accept

KANBAN-DONE A-03
