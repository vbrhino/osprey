# R-12 review — code-guidelines, round 2

fmt, clippy `-D warnings`, tests (916 passed): green. `grep -rn misrouted src`: empty.

Round-1 findings:

- `Backend::connect` swallowed a failed send — fixed: returns `Err(Unsupported("the connection thread stopped"))` for both engines; `open_connection` fails the link via `connect_failed`. No new defect.
- `fail_unsupported` wrap/unwrap — fixed; `Unsupported` doc now matches its content.
- `connect` took `&ConnConfig` and cloned — fixed: by value, Sql arm moves it, Redis borrows for `from_conn`.
- `execute` returns `bool` — taste, left; acceptable.
- Spawn-then-drop of a worker for a bad Redis index (connection.rs `open_connection`) — not changed. Behaviour is correct and tested; cost is one short-lived thread on a user click. Not a defect.
- src/ui/app/tests/redis.rs:522 — `drop(workers.last());` is still there; no-op on an `Option<&_>`. Cosmetic only.

No new defects introduced by bb7e8d3.

VERDICT: accept

KANBAN-DONE R-12
