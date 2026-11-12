# T-02 review — test-coverage (r2)

`cargo test -q`: 1229 passed, 0 failed. Re-check of r1 findings:

1. ascii_class edges — fixed (`ascii_and_non_ascii_names_and_filters_match_without_case`: `AB` vs `ab_2`, filter longer than name, non-ASCII names).
2. non-ASCII / fold path — fixed (same test: `Ünder_ab`, `café`, `ÉCOLE`, filter `é`).
3. limit early stop — fixed (`the_limit_counts_label_prefixes_and_earlier_column_prefixes`: label prefix, schema-skip, earlier column prefix). Minor: the `sales.` case asks limit 3 over 2 matches, so it exercises the skip but not the break; not blocking.
4. NOT fixed — examples/perf_core.rs:200 `is_over` still compares the **median** to `budget_ms`; acceptance criterion is p95 ≤ 1.5 ms. A p95 regression with a healthy median passes the gate; the `complete_20k` criterion is unenforced. Fix: gate this scenario (or all) on `p95_ms`.
5. fixed — each tail now asserts its first candidate (`SELECT`, `s0.Obj_0`, `col_0`), so a wrong trigger fails the run.

No new defects from the fixes.

VERDICT: rework

KANBAN-DONE T-02
