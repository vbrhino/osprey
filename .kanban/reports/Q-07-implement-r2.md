# Q-07 — implement report (r2, rework round 2)

Commit `453c3e9` on `kanban/Q-07`. Only `src/model/sort.rs` changed this round (`src/model/mod.rs` untouched).

## Findings fixed

| Finding | Fix |
| --- | --- |
| architecture + code-guidelines: `str::parse::<f64>` accepts `NaN`/`inf`; `partial_cmp(..).unwrap_or(Equal)` is not a total order — `sort_by` can panic or misorder | `compare` now uses `x.total_cmp(y)`: total order, no fallback branch. `NaN` sorts after every finite number, `-inf` before; both stay `Key::Number`. New test `non_finite_numbers_have_one_place_in_the_order` (ascending `-inf, 9, 10, NaN, geen`; descending the mirror). Verified it catches the old code: reverting to `partial_cmp(..).unwrap_or(Equal)` makes that test fail. |
| code-guidelines: `keys[(*a) as usize]` deref/paren noise | `keys[*a as usize]` |
| code-guidelines: `Key::Text` doc misstates which kinds fold | doc now: "ignoring case in a Text column, by its bytes in any other, including the cells of a Number column that did not parse"; `compare`'s doc states the total order |
| test-coverage: stability only tested on Text ties; Number ties and NULL ties untested; NULL rows indistinguishable | `equal_rows_keep_their_original_order_in_both_directions` now sorts a three-column set (Text / Number / row-id) over every kind of tie — case-folded text, `1` vs `1.0`, NULL vs NULL, unparseable vs unparseable — and reads the row-id column, so ties are observable: ascending `1,4,2,3,5,6`, descending `5,6,2,3,1,4` |
| test-coverage: NULL placement only on a Number column | `null_sorts_first_ascending_and_last_descending` now also sorts a `varchar` column with NULLs (asc `-,-,a,b`; desc `b,a,-,-`) |
| test-coverage: 1M-row input strictly descending, an easy case for the std sort | input is now a deterministic LCG scramble of 1..1 000 000 (wrapping ops, no overflow) |

## Findings left as written (both reviewers marked them taste / not a defect)

- `kind` threaded through `compare` (re-checked per comparison). Encoding fold-vs-bytes in the key
  (`Key::Folded` vs `Key::Text`) needs an unreachable cross arm to stay exhaustive; the measured cost is
  ~100 ms for 1 000 000 rows, so the branch is not the budget. Left.
- `value_kind` allocates one lower-cased `String` per call — once per column, not per cell. Left.
- Precomputing lowercase text keys (architecture: "No change needed") — allocates per row. Left.
- test-coverage: no sort test passing `ValueKind::Date`/`ValueKind::Bit`. Date and Bit take the identical
  branch as Other, and no Date/Bit cell text changes order when parsed or folded (ISO dates and `0`/`1`
  sort the same either way), so such a test asserts nothing the `Other` test does not — the standards rule
  out coverage-only tests. Left.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All three green: fmt no-op, clippy no warnings, `cargo test -q` → 625 passed, 0 failed, 5 ignored (lib),
2 passed in `bench_ingest`, integration suites pass.

Perf AC, release mode, scrambled Number input:

```
cargo test --release --lib -- --ignored model::sort
test model::sort::tests::a_million_number_rows_sort_in_under_a_second ... ok
```

Measured 97–102 ms for 1 000 000 rows (timer around `sort_order` only; the test asserts < 1 s).

## Left open

- **`ColumnMeta.type_name` is not a server type name** (unchanged from r1, out of Q-07's boundaries):
  `db::worker::columns_of` (src/db/worker.rs:844) writes `format!("{:?}", column.column_type())` — TDS wire
  names `Int4`, `Intn`, `Decimaln`, `BigVarChar`, `Datetimen`, `Bitn` — which `value_kind` maps to `Other`,
  so a real query result would sort its numbers as text. Needs a follow-up card: either `columns_of` uses
  `column.type_().name()` (real `int` / `nvarchar` / `decimal`) or `value_kind` learns the wire names.
  Q-08's filter defaults read the same field and have the same problem.
- Descending of unparseable text in a Number column (first descending, mirror of ascending) is confirmed
  consistent by the architecture review — no change requested, no change made.

KANBAN-DONE Q-07
