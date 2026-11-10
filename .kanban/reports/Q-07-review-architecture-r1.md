# Q-07 review — architecture (r1)

Checked: `git diff build...HEAD` touches only `src/model/sort.rs` and one `pub mod sort;` line in `src/model/mod.rs`. Public signatures (`ValueKind`, `value_kind`, `sort_order`) match `.kanban/architecture.md`. `cargo fmt --check`, `clippy -D warnings` and the 8 sort tests pass. The release `#[ignore]` check passes (1M rows in about 0.05 s test time). No threading, traits or generics were added.

## Findings

- src/model/sort.rs:70 (`keys_of`) with :91 (`compare`) — `str::parse::<f64>` accepts `"NaN"`, `"inf"` and `"infinity"`. A NaN becomes `Key::Number(NaN)` and `partial_cmp(..).unwrap_or(Equal)` makes NaN "equal" to everything. That is not a total order, and Rust's `sort_by` may panic ("user-provided comparison function does not correctly implement a total order") or return an inconsistent order. A Number column cell reading `NaN` (a float column through a cast or a user query) would crash the UI thread. Fix: use `f64::total_cmp`, or treat non-finite parses as `Key::Text` (unparseable, so after every number). Add a test with `"NaN"` and `"inf"`.

- src/model/sort.rs:96 — Text folding runs `chars().flat_map(char::to_lowercase)` inside every comparison, about n·log n times for a Text column. This meets the card (the 1 s criterion covers Number only) and is not a defect. Precomputing lowercase keys would allocate per row. No change needed.

## Notes (not findings)

- Unparseable Number cells sort after every number ascending and first descending. That is the mirror of the card's "after every number" wording, and it is consistent with NULL.

VERDICT: rework

KANBAN-DONE Q-07
