# R-17 implement r2

## Changed
- `src/ui/index_tree.rs` (tests only), per test-coverage review r1:
  - `reset` test now checks open rows, fields and filter are forgotten (was vacuous).
  - new: per-index pending ids and stale/wrong-index/failure answers are rejected.
  - new: failed listing shows its message; stale failure leaves a stored listing alone.
  - new: empty mapping shows "no fields".

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (950 passed).

## Open
- Not done (minor, taste): per-frame `to_lowercase` of names in `rows`; `starts_with("alias")` kind inference; filter-on-alias/empty-filter test.

KANBAN-DONE R-17
