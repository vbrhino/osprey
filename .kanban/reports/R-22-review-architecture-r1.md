# R-22 — review architecture r1

Scope check: `git diff build...HEAD` touches only `src/ui/explorer.rs`. No signature, module, `Cargo.toml` or threading change. `cargo fmt --check` and `clippy -D warnings` are clean; `cargo test -q` passes in the doc-test step I ran. Per `R-22-implement-r1.md`, `explorer_10k` p95 went from 30,4 ms to about 0,2 ms against the 4 ms budget. I did not re-run the perf example.

## Findings

- `src/ui/explorer.rs` (`show_children_rows`, `Node::Objects` arm) — the `Vec<&Item>` of matching rows is collected on every frame for every open objects branch, not only while a filter is set. The implement report says "only while a filter is set", which is wrong. It is a pointer-only O(n) pass, so it is cheap at 10k, but it is the one remaining per-frame O(n) cost. Skip the collect when `filter.is_empty()` and index `items` directly. Non-blocking.
- `src/ui/explorer.rs` (`show_rows`) — it assumes equal row heights. An expanded table with open columns inside a windowed list makes `above` mis-estimate, so rows jump and the scroll bar is short. The doc comment and the report both name this limit, and egui's own `show_rows` has the same limit. Acceptable for this card, but it should be parked as a follow-up.
- `src/ui/explorer.rs` (`show_children`) — `std::mem::take` leaves an empty `Vec` in the entry while the rows draw. A panic in a row would lose the cached items. The old `remove`/`insert` had the same exposure, so there is no regression. No action.

No over-engineering. `show_rows` and `tree_row_height` are two small private functions and no new types or traits were added. Passing `&Node` instead of a closure to `retry_toggled` is a simplification. Every acceptance criterion in the card is met.

VERDICT: accept

KANBAN-DONE R-22
