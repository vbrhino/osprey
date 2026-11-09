# Review M-12 — architecture — r1

Scope check: `git diff build...HEAD` touches only `src/ui/session.rs`. `Status`, `Session` and the `start_query` / `is_running` / `apply` signatures match `architecture.md`. No egui, no I/O, no new traits or generics. `cargo fmt --check`, `clippy -D warnings` and `cargo test` are clean (7 session tests pass, 1 ignored).

## Findings

- `src/ui/session.rs:85-99` (`QueryDone` / `QueryFailed` arms) and `:120-131` (`add_rows`): the only guard is `query_id == self.query_id`. Once the current query reaches `Failed`, nothing stops its own later events. The worker does not know the UI rejected a chunk, so it keeps streaming and then sends `QueryDone`, which overwrites `Failed("result too large")` with `Done { rows: total_rows }`. A later, smaller `Rows` chunk can still `append`, so the set gets a hole in the middle with no visible error.
  - Why it matters: the acceptance criterion "CapacityError sets Failed" holds only until the next event. In the real flow the user sees `Done` over a silently truncated grid, which is the corruption this story exists to prevent.
  - Fix: treat `Failed` as terminal for the current query. Ignore `ResultStarted`, `Rows`, `QueryDone` and `QueryFailed` unless `query_id == self.query_id && self.is_running()`. Add a test: capacity failure, then `QueryDone`, and `Failed` stays. The test needs a seam smaller than 4 GiB, or put the assertion in the existing ignored test.
- `src/ui/session.rs:117-125` (`add_rows`, the `set.columns().is_empty()` branch): `Rows` without a prior `ResultStarted` silently takes the chunk's columns. The protocol always sends `ResultStarted` first, so this branch handles a case that cannot happen and would hide a worker bug. Minor and not blocking: drop it and rely on `append`'s `debug_assert`, or keep it and say in the doc comment that it is defensive.

VERDICT: rework
KANBAN-DONE M-12
