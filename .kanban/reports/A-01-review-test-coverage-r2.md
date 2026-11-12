# A-01 review — test-coverage (r2)

`cargo test -q`: green (1045 passed).

## r1 findings
- Kv/Es backend untested — fixed: `redis.rs` `a_redis_thread_that_ends_while_connecting_...` drops a real Kv worker handle, drains, asserts link removed, held run dropped, tree error shown, Connect reopens.
- Link without running tab — fixed: `connection.rs` `a_connected_link_whose_thread_ended_says_so_without_a_running_query` asserts session status and status line; the connecting case is covered by the Redis test.
- Double `drain_events` — fixed: second call removed.

## New defects from the fix
- None blocking. Note (low, not rework): the "set once" guard in `channel_closed` (`status != Failed(THREAD_STOPPED)`) has no repeated-drain test; removing the guard keeps all tests green. Behaviour is still correct without it, only per-frame churn.

VERDICT: accept

KANBAN-DONE A-01
