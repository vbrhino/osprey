# P-11 review — test-coverage, round 1

Checked: `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test --lib export` (8 passed). Diff `build...HEAD`: `src/model/export.rs` only.

## Findings

- `src/model/export.rs:152-154` + test `rows_range_writes_a_slice_and_clamps_past_the_last_row` (l.447) — JSON is the only format whose output depends on the range start (`row > first` decides the `,`), yet JSON is only tested with `0..n` and the empty `3..3`. Mutant `row > 0` survives every test and makes `Some(1..3)` emit `[,{…},{…}]`, invalid JSON. Add a JSON case with a non-zero start and ≥2 rows, e.g. `Some(1..3)` → `[{"n":"2"},{"n":"3"}]`.
- `src/model/export.rs:175-191` + test `json_suffixes_duplicate_column_names` (l.401) — the suffix can collide with a real column: columns `v, v_2, v` give keys `v, v_2, v_2`, so a column is lost — the exact failure the AC ("duplicate column names get `_2`, `_3`") exists to prevent. No test covers a name that already looks like a suffix; adding one (`["v","v_2","v"]` must yield three distinct keys) exposes a real defect.
- AC "the writer streams row by row (no whole-output `String`)" — no test. `export_reports_a_writer_that_fails_halfway` (l.460) does not cover it: an implementation that builds the full output in a `String` and calls `write_all` once fails identically there. Add a writer that records the largest single `write` (or bytes written before the last row is reached) and assert it stays bounded by one row, over a result set of many rows.
- `src/model/export.rs:103` — CSV quoting on a bare CR is untested: the only CR value (l.351) also has `\n`, so dropping `'\r'` from the quote set survives. Add a value `"a\rb"` → `"\"a\rb\""`.
- `src/model/export.rs:234` — Markdown bare CR → `<br>` is untested: the test value `p\nq\r\nr` (l.418) only hits `\n` and `\r\n`. Mutant that drops `b'\r'` from the third arm survives and leaves a raw CR in the table. Add `"a\rb"` → `a<br>b`.
- `src/model/export.rs:84,117,199` — header escaping is untested in CSV, TSV and Markdown: replacing `csv_field`/`tsv_field`/`markdown_cell` on the column name with a raw write survives. Column names like `a,b` or `x|y` come from aliases; one header case per format (or one combined test) catches it.

VERDICT: rework

KANBAN-DONE P-11
