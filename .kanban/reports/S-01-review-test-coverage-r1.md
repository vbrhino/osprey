# S-01 review — test-coverage (round 1)

Ran `cargo test -q`: 10 passed (6 new in `src/es/index_query.rs`). Findings:

1. src/es/index_query.rs:~430 (`operators_default_first`) — asserts only `[0]` and 3 `contains`/`!contains` checks. The lists per type are never asserted. AC: "`operators(es_type)` per the table, default first (tested)". Bugs that pass: `Like` added to `long`/`date`, `AtLeast` added to `keyword`, `IsNull` dropped from `boolean`, order of items 2..n changed, `date_nanos`/`constant_keyword`/`wildcard`/`match_only_text` mapped to `Other`. Fix: table-driven test comparing the full slice for one type per family.

2. src/es/index_query.rs:~215 (`clause`) — the `_ => Err("… is not available for type …")` arm has no test. Examples: `Like` on a number, `AtLeast` on text/keyword/boolean. If the arm turned into a silent skip or a wrong clause, nothing fails. Add a case per family that expects `Err` and names the field.

3. src/es/index_query.rs:~250 (`escape_wildcard`) — only `"ab"` is tested for keyword `Like`. A value with `*`, `?` or `\` is where the escaping matters (a user-typed `*` becoming a real wildcard). Remove the escape and every test still passes. Add a keyword `Like` case with `a*b?c\d` expecting `*a\*b\?c\\d*`.

4. src/es/index_query.rs:~262 (`typed`, Boolean) — `"1"`/`"0"` mapping and the invalid-value error ("is not true or false") are untested. The only boolean cases are `"true"` and `"false"`. Add `1`→true, `0`→false and `maybe`→Err naming the field.

5. src/es/index_query.rs:~395 (`bad_number_names_the_field`) — covers only `Equals` on `long` with `1; x`. The `range` paths (`AtLeast`/`AtMost` on number) go through the same `typed`, but nothing proves they refuse bad input. Other bad inputs are also untested: `abc`, a leading `+`, `NaN`. It also never asserts the message names the value or shape beyond the field. Cheap to extend: loop over ops (Equals, NotEquals, AtLeast, AtMost) × bad values. Without it, a shortcut like `AtLeast => Value::String(value)` ships unnoticed.

6. src/es/index_query.rs:~160 (bucket assembly in `console`) — never tested with search + a filter + a must_not chip together. Existing cases have one clause kind each. A bug such as putting `must_not` under `filter`, dropping a bucket when another is non-empty, or keeping only the first chip is not caught. The AC says "all of them ANDed". Add one test with search + 2 filters + 1 NotEquals + 1 IsNull, asserting all three arrays and their order.

7. src/es/index_query.rs:~330 (`search_text_and_empty_chips`) — "empty chips left out" is tested only for a `Like` chip with an empty value. Empty `Equals`/`AtLeast`/`NotEquals` (the `chip.value.is_empty()` guard covers them all) are not. An empty `NotEquals` landing in `must_not` as `term: ""` would be a real bug, and nothing catches it. Also, `IsNull` is exempt from the empty check; that is tested only with `""`. Broaden it to a loop over ops.

8. src/es/index_query.rs:~420 (`sort_on_text_uses_keyword_subfield`) — missing cases:
   - sort on a field absent from `types` (should fall through to the plain field)
   - sort on a `keyword` or `match_only_text` field
   - sort on a `text` field that is not full text because only `title.keyword` is present, with no `title`
   - `order` set together with filters (sort sits next to `query`)
   One test mixes three scenarios by mutating `query`, so a failure is harder to pin down. `match_only_text` is also `Family::Text`, so the same Err path should be asserted for it.

9. src/es/index_query.rs:~445 (`cycle_order_walks_three_states`) — missing the transition desc on field `a` → click `b` (must restart at asc, not stay desc). Only asc→`b` is covered. The `_ =>` arm with `Some((_, true))` and a different field is the case a `take()`/guard mistake would break.

10. src/es/index_query.rs:~275 (`operator_table_clauses`) — covers few types in the family match: no `float`/`scaled_float`/`unsigned_long`, no `constant_keyword`/`wildcard`/`match_only_text`, no `date_nanos`. A typo in one `family()` string arm passes. Unknown field (column not in `types` → `""` → `Other`) is also untested. Cheap: add rows or a separate `family` test via `operators()`/`clause` for each listed type name.

11. src/es/index_query.rs:~340 (`values_are_json_escaped`) — AC says a value with `"`, `\` and newline round-trips through `serde_json::from_str` of the body. The test does round-trip, but `Equals` on keyword and the search text are the only carriers. `Like` (`match`/`wildcard`), `match_phrase` and a `"` inside a field name are not exercised. Weak, not wrong. Optional.

12. `size` — `IndexQuery.size` is public, but no test sets it to a non-1000 value to prove the body reads the field instead of a literal. Minor.

Redundant or trivial tests: none. Every present test guards a real behaviour. The problem is gaps, not noise.

VERDICT: rework
KANBAN-DONE S-01
