# N-16 review — architecture (r2)

Scope check:
- `git diff build...HEAD` touches only `src/ui/explorer.rs`.
- The public surface still matches `architecture.md`: `ExplorerAction`, `Explorer::{new,reset,request,apply,show}` and `select_top_sql`.
- No new dependencies, traits or generics, and no threading or channel code.
- `cargo fmt --check`, `clippy -D warnings` and `cargo test` pass (193 tests).

The r1 finding is resolved:
- `show_children` only requests a node it has never seen (`!loaded.contains_key`). An open failed node now keeps showing its error and sends no new queries.
- `retry_toggled` sends a retry only when a header is toggled. It uses `header_response.changed()`, which egui 0.37 sets on a toggle (`collapsing_header.rs:581,585`).
- `retry` turns `Failed` into `Loading` before sending, so each failure costs at most one query.

## Findings

None.

VERDICT: accept
KANBAN-DONE N-16
