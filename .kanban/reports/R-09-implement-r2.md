# R-09 implement r2

## Changed
- No files. Round 1 commits (29f4b02, 001e42a) stand; worktree clean.

## Verification
- `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (889 passed).
- UAT run (`cargo test --test uat -- --ignored --test-threads=1`): 6 passed, 1 failed.
  - green: sorting_orders_newest_first, two_connections_side_by_side, a_redis_customer_opens_as_fields_and_values, a_read_only_cache_refuses_a_set, plus R-08's two.
  - red: filtering_orders_of_one_customer.

## Open
- Still red for the r1 reason: editor SQL is `[customer_id] = N'42'`, not `= 42`.
- Cause: `src/db/worker.rs::columns_of` names types with Debug of tiberius `ColumnType` (`Int4`, `NVarchar`...); `src/model/sort.rs::value_kind` matches SQL names (`int`, `nvarchar`...). Most columns become `ValueKind::Other`.
- Fix needs `src/` (translate in `columns_of`, or extend `value_kind`; `tests/live.rs:548` pins the driver naming). R-09 boundary is `tests/uat/*` only. Needs a card or a boundary lift.
- `ui::theme::pill` has no accessible name; the scenario asserts profile name + READ ONLY chip instead.

KANBAN-BLOCKED R-09 — filtering_orders_of_one_customer needs a src/ change (column type names: db/worker.rs::columns_of vs model/sort.rs::value_kind); outside the tests/uat boundary.
