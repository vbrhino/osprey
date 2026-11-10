# N-16 review — architecture (r1)

Scope check: `git diff build...HEAD` touches only `src/ui/explorer.rs` (`pub mod explorer;` already in `ui/mod.rs`). Public surface matches `architecture.md` exactly (`ExplorerAction`, `Explorer::{new,reset,request,apply,show}`, `select_top_sql`). No new deps, traits or generics; no threading or channel code. `cargo fmt --check`, `clippy -D warnings`, `cargo test` pass.

## Findings

- `src/ui/explorer.rs:162-165` with `:80-89` — a failed node is asked for again **every frame while its header stays open**, not on collapse + expand. `show_children` runs every frame for an open node and calls `request`, which accepts `Failed`. So `Failed` turns back into `Loading`, another `Explore` goes out, the answer fails again, and the loop repeats at DB round-trip speed. Each event repaints the UI (`notify`), so the loop never stops. Why it matters:
  - It breaks the AC ("retried by collapsing and expanding again").
  - It breaks the performance rule "Explorer nodes load once on first expand".
  - The DB thread has one client and runs one command at a time (architecture §Threads), so the stream of `Explore`s queues in front of the user's `Execute`s.
  - The red error barely shows before it flips back to "loading…".
  - Fix: only re-request a failed node on a real expand transition. Either track open/closed (e.g. `CollapsingHeader::show(..).openness` / `body_returned`) and request only when a node becomes open, or clear `Failed` entries on collapse so the next expand requests again. Add a test that a `Failed` node does not re-request without a collapse.

VERDICT: rework
KANBAN-DONE N-16
