# R-12 implement r3

## Changed
- `src/ui/link.rs`: `Backend::connect` takes `ConnConfig` by value (no clone) and returns a closed command channel as `Err(Unsupported("the connection thread stopped"))`, so `open_connection` fails the link visibly (as `execute` does); `Unsupported` doc now says what it carries.
- `src/ui/app/connection.rs`: `fail_unsupported` formats the message directly (no wrap/unwrap); non-Explain command on Redis reads "This command is not available on Redis".
- `src/ui/app/tests/redis.rs`: new test `a_redis_command_sent_to_a_sql_connection_fails_the_tab` (send_kv site). `drop(workers.last())` kept with a comment: `KvWorkers::last` pops the queue, so it discards the refused connection's thread; it is not a no-op (review finding was wrong).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green. `grep -rn misrouted src`: empty.

## Open
- `Backend::execute` returns `bool` (architecture says `()`); kept for the stopped-thread tab behaviour.
- A refused Redis index still spawns and drops a thread (connect lives on the spawned backend).
- Not done: direct tests for `Backend::shutdown` on Kv and the non-Explain command site.

KANBAN-DONE R-12
