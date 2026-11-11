# S-01 review — test-coverage (round 2)

Re-review of commit b05d517. `cargo test -q`: all pass (990 lib tests, 0 failed).

Round 1 findings:

1. operators lists — fixed. `operators_per_type_default_first` compares the full slice for 21 type names, covering every family and its aliases.
2. unavailable operator arm — fixed. `unavailable_operator_is_refused_naming_the_field` covers 8 type/operator pairs and checks the field name in the error.
3. wildcard escaping — fixed. `keyword_contains_escapes_wildcards` asserts `*a\*b\?c\\d*`.
4. boolean values — fixed. `boolean_values` covers 1/0/true/false and `maybe` → Err naming the field.
5. bad numbers on every operator — fixed. `bad_number_refused_for_every_operator` runs 4 operators × 4 bad values.
6. combined buckets — fixed. `search_filters_and_exclusions_combine` asserts the three buckets and their order.
7. empty values for every valued operator — fixed. `empty_value_chips_are_left_out`.
8. sort cases — fixed. `sort_field_by_type` covers keyword sub-field, refusal, `match_only_text`, only `.keyword` mapped, plain, unknown field, next to a filter.
9. cycle desc → other field — fixed (`cycle_order_walks_three_states` extended).
10. family coverage in the clause table — fixed. Added `match_only_text`, `constant_keyword`, `wildcard`, `float`, `scaled_float`, `unsigned_long`, `date_nanos` and the unknown type `""`.
11. escaping carriers — optional in round 1, left as is. Not a defect.
12. size — fixed. `size_is_read_from_the_query`.

No new defects: no redundant or vacuous test, no change to production code.

VERDICT: accept
KANBAN-DONE S-01
