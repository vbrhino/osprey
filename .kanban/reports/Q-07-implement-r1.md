# Q-07 — implement report (r1)

## Changed

- `src/model/sort.rs` (new, 335 lines): `ValueKind` (Text/Number/Date/Bit/Other), `value_kind(type_name)`,
  `sort_order(rs, col, kind, descending) -> Vec<u32>`; private `Key<'a> { Null, Number(f64), Text(&'a str) }`,
  `keys_of`, `compare`. Public surface is exactly the architecture's.
- `src/model/mod.rs`: `pub mod sort;`

## How it meets the constraints

- Permutation only: `sort_order` returns row indices; the arena is never reordered or copied, keys borrow
  the cell text (`Key::Text(&'a str)`).
- Number: one `parse::<f64>()` per row in `keys_of`, nothing parsed in the comparator.
- Text: `chars().flat_map(char::to_lowercase)` compared element-wise, no allocation per comparison.
- Descending: the comparator's `Ordering` is reversed inside a stable `sort_by` — the ascending result is
  never reversed, so equal keys keep their original row order in both directions.
- Order of keys: `Null` < `Number` < `Text` (text that does not parse in a Number column). Descending mirrors
  that whole order, which is what puts NULL last descending.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All three green: fmt no-op, clippy no warnings, `cargo test -q` → 624 passed, 0 failed, 5 ignored (lib),
plus 2 passed in the `bench_ingest` example tests and the integration suites.

Perf AC, release mode:

```
cargo test --release --lib -- --ignored model::sort
test model::sort::tests::a_million_number_rows_sort_in_under_a_second ... ok
```

Measured 12–13 ms for 1 000 000 rows of one Number column (timer around `sort_order` only, set built
before it; the test asserts < 1 s).

## Tests (each names the bug it catches)

`every_server_type_maps_to_its_kind`, `number_column_sorts_by_value_with_unparseable_text_last`,
`text_column_sorts_ignoring_case`, `null_sorts_first_ascending_and_last_descending`,
`equal_rows_keep_their_original_order_in_both_directions`,
`sorting_a_column_reads_that_column_of_every_row`, `a_trailing_partial_row_is_left_out_of_the_order`,
`other_kinds_compare_their_text_as_it_is`, plus the ignored million-row timing test.

## Left open

- **`ColumnMeta.type_name` is not a server type name.** `db::worker::columns_of` (src/db/worker.rs:844)
  fills it with `format!("{:?}", column.column_type())`, i.e. TDS wire names: `Int4`, `Intn`, `Decimaln`,
  `BigVarChar`, `Datetimen`, `Bitn`. `value_kind` as specified maps those to `Other` (only `NVarchar`,
  `NChar`, `Xml`, `Bit`, `Money`, `Guid` land right), so sorting real query results would compare numbers as
  text. Out of Q-07's boundaries; needs a follow-up card either to have `columns_of` use
  `column.type_().name()` (the real `int` / `nvarchar` / `decimal`) or to teach `value_kind`/`Filter::new`
  the wire names. Q-08 (table query filter defaults) reads the same field and has the same problem.
- **Descending of unparseable text in a Number column**: implemented as the mirror of ascending, so it comes
  first descending (after every number ascending). The card only pins NULL first/last; if the intent is
  "unparseable always last", that is a one-line change in `compare`.
- Nothing else: grid header (Q-09) and the sort thread (Q-25) are out of scope and untouched.

KANBAN-DONE Q-07
