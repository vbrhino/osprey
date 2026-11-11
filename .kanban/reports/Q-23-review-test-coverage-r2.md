# Q-23 review — test-coverage, round 2

Scope: `git diff build...HEAD`, focus on r2 delta `60bcb50..24f9ddf`. `cargo fmt --check`, `clippy -D warnings`, `cargo test -q --lib` green (850 passed).

## r1 findings

| r1 | Status | Evidence |
|---|---|---|
| 1 Ctrl+P vacuous / not disabled | fixed | `show_search` returns on `tab_is_kv()`; the test draws two frames; `ctrl_p_still_opens_the_search_on_a_sql_tab` is the positive control. Mutation (guard removed in a scratch copy) → `explain_the_ai_and_the_search_are_off_for_a_redis_tab` fails at `redis.rs:303`. |
| 2 Explain button / completion | Explain fixed; completion has no test (see note) | `panels.rs` interception dropped; editor action goes to `explain()` (`app.rs:970`), which the test covers. |
| 3 Redis disconnect | fixed | `disconnecting_a_redis_connection_sends_its_own_disconnect`. Also `misrouted` `debug_assert!` makes any SQL command sent to a Redis link panic in tests; it already flushed out `LoadCatalog` on `ContextChanged`, which `open_redis` now exercises in every Redis test. |
| 4 Redis cancel | fixed | `cancelling_a_redis_query_raises_the_redis_threads_flag` reads the handle's own `Arc`, so a wrong `Backend::Kv` arm fails it. |
| 5 TYPE fallback | fixed | `a_key_of_unknown_kind_is_opened_with_type`. |
| 6 stale connect error | fixed | `a_fixed_profile_stops_complaining_in_the_tree`. `ScanFailed` routing is still untested; low, not blocking. |

## Findings

None blocking.

## Note for the overseer (not a test-coverage defect)
- AC 4 "completion disabled": a Redis tab gets an empty catalog, but `editor.rs` (outside this card) still offers SQL keywords (implement-r2 "Left open"). An empty catalog on a Redis link that never loads one shows no difference, so no test here could fail. That AC is only partly met. Accept it or split it into a card for `ui/editor.rs`.

VERDICT: accept
KANBAN-DONE Q-23
