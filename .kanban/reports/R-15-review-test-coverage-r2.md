# R-15 review — test-coverage, round 2

`cargo test -q`: 873 passed. Commit 17bdefe checked against the round-1 findings.

## Round-1 findings

1. Fixed. `column_types_follow_all_values` covers all-integer → `long` and mixed (string+number, bool+number) → `keyword`. It also covers a hit without `_source`.
2. Fixed. `bucket_edge_cases` covers a numeric `key` without `key_as_string` (type `long`, cell "7").
3. Fixed. `bucket_edge_cases` covers a missing sub-aggregation (NULL), a missing `doc_count` (NULL), and a `value`-less sub-aggregation (no column).
4. Fixed. The test uses `b_terms` / `a_max` so sorted order is observable, and a comment documents that sorted key order is accepted.
5. Fixed. `aggregation_without_numbers_lists_leaves` covers `buckets` as an object and the leaf fallback. `aggregation_set` no longer returns `Option`, so the non-object case is a leaf set too.
6. Fixed. `hits_set_is_kept_unless_empty_beside_aggregations` covers empty hits alone (3 columns, 0 rows) and hits plus aggregations (hits first).
7. Fixed. `short_columnar_row_is_null_padded` covers a short row and a non-array row, and the test no longer claims more than it checks.
8. Not raised again (low value, no change).
9. Fixed. `non_object_bodies_become_leaves` covers null, scalar (`double`), and a scalar array. The empty `{}`/`[]` container case is not asserted; minor, not blocking.
10. Fixed. `mixed_array_skips_scalars` covers a scalar among objects and nested values as JSON text.
11. No action needed.

## New defects from the fix

None. The new tests assert behaviour and would fail on the bugs they target; the `aggregation_set` refactor is behaviour-neutral for the existing tests.

VERDICT: accept

KANBAN-DONE R-15
