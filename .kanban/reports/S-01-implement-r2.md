# S-01 implement r2

## Changed
- `src/es/index_query.rs` (tests only): addressed test-coverage findings 1–10, 12.
  - `operators_per_type_default_first`: full slice per ES type, all family names.
  - `unavailable_operator_is_refused_naming_the_field`: Err arm per family.
  - `keyword_contains_escapes_wildcards`, `boolean_values` (1/0/maybe), `bad_number_refused_for_every_operator` (4 ops × 4 bad values).
  - `search_filters_and_exclusions_combine`: all three buckets together, order asserted.
  - `empty_value_chips_are_left_out`: every valued op.
  - `sort_field_by_type` replaces the old sort test: keyword sub-field, refused (text, match_only_text), only `.keyword` present, keyword, unknown field, with a filter present.
  - `cycle_order`: desc on a → click b restarts at asc (and back).
  - `operator_table_clauses`: rows for match_only_text, constant_keyword, wildcard, float, scaled_float, unsigned_long, date_nanos, unknown type.
  - `size_is_read_from_the_query`.
- Not done: finding 11 (optional; escaping of `Like`/`match_phrase` carriers and `"` in field names).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green.

## Open
Finding 11 only.

KANBAN-DONE S-01
