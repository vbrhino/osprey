# R-15 review — test-coverage, round 1

Ran `cargo test -q`: 866 passed. `value_kind` matches the architecture list (`.kanban/architecture.md:1107`).

## Findings

1. src/es/reply.rs:379-410 — hits test never has an all-integer column and never a mixed column. "all integers `long`" and "mixed `keyword`" are two criteria with no failing test. `qty` is 2 then 3.5, so it only proves the Integer+Float → double merge. Breaking `JsonKind::of` or `merged` for Integer, or making Mixed `double`, would pass. Add a hit column with only ints (→ `long`) and one with string+number or bool+number (→ `keyword`).
2. src/es/reply.rs:413-435 — bucket `key` type is only seen as `keyword`, because every bucket has `key_as_string`. A numeric `key` without `key_as_string` (terms on a long field) should be `long` and shown as its number. That fallback (`bucket_key` `or_else`) is untested. Dropping the fallback leaves `key` NULL and nothing fails.
3. src/es/reply.rs:413-435 — buckets edge cases untested:
   - a sub-aggregation without `value` (e.g. `stats`) is skipped
   - a bucket missing a sub-aggregation present in another bucket gives NULL
   - a bucket missing `doc_count` gives NULL
4. src/es/reply.rs:413-435 — the test names aggregations `by_day` and `stats`, which happen to sort alphabetically. `serde_json::Map` here is sorted, not response order. Nothing tests two aggregations whose names are not already in order. If the intended order is response order, this is a real defect; if sorted order is accepted, the test should say so.
5. src/es/reply.rs:130-141 — the `aggregation_set` fallback to `leaf_set` has no test. This is a non-bucket aggregation with no numeric field, e.g. `{"value_as_string": "x"}` or `{"hits": ...}` from `top_hits`. Likewise nothing covers `buckets` as an object (keyed filters/range).
6. src/es/reply.rs:29 — the rule "hits shown unless empty with aggregations present" has two branches. `hits: []` with aggregations is tested (set count 2). Not tested:
   - empty hits without aggregations → one set, 3 columns, 0 rows
   - non-empty hits plus aggregations → hits set first, then aggregation sets
   - a hit with no `_source`
7. src/es/reply.rs:437 — the comment says "short rows are NULL" but the test only passes an explicit `null`. The `cells.get(index)` path for a row shorter than `columns`, and a non-array row, are untested. The comment claims a check that does not exist.
8. src/es/reply.rs:438-450 — columns with a missing `type`/`name` (→ empty string) are untested. Low value; mention only.
9. src/es/reply.rs:468-476 — the `leaf_set` test covers only strings. Missing:
   - the `value` column type from numbers/bools/mixed
   - an empty object or array leaf (`flatten` on `[]` or `{}` at the top gives a row with an empty `path`)
   - scalar top-level body (`shape` `other` arm)
   - `Value::Null` → no sets
   - top-level array without objects (`["a","b"]` → leaf set with paths `""`)
10. src/es/reply.rs:452-466 — `_cat` test does not check cell values besides one NULL, and has no non-string/nested value (a `_cat` object with a nested value or numbers → type and JSON text). Fine for the criterion, but a mixed array (objects plus scalars) is untested; `item.as_object()` skips scalars and `item.get(name)` yields NULL rows.
11. src/model/sort.rs:185-205 — `value_kind` tests cover each added type, and `"date_nanos"`. Not asserted: that a mixed-case or parameterised ES name still maps (the function lower-cases and strips parameters). Negligible; no action needed.

No dedicated test for the "first-seen order over the hits" across objects other than the one hits test. That test does pin it (`extra` after `tags`), so it is adequate.

Items 1, 2 and 4 are the real gaps against acceptance criteria. Items 3, 5, 6 and 9 are edge cases of listed criteria.

VERDICT: rework

KANBAN-DONE R-15
