# Review M-12 — architecture — r2

Scope check: `git diff build...HEAD` still touches only `src/ui/session.rs`. The public signatures match `architecture.md`. No egui, no I/O, no new abstractions. `cargo fmt --check`, `clippy -D warnings` and `cargo test` are clean (70 passed, 2 ignored).

r1 findings:
- Terminal `Failed`: fixed. `accepts()` (`src/ui/session.rs:113`) requires the current id and a running query, so after `Failed` the query's later `Rows`, `ResultStarted` and `QueryDone` change nothing. `a_failed_query_ignores_the_rest_of_its_stream` covers it, and the capacity path reaches the same `Failed` state.
- Columnless gap set takes the chunk: kept and documented as defensive (`:124-127`), with a test. This was one of the two options r1 offered, so it is resolved.

## Findings

None.

VERDICT: accept
KANBAN-DONE M-12
