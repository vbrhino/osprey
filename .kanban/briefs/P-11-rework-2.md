# P-11 — Export: CSV, TSV, JSON, Markdown, INSERT

You implement card P-11 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/P-11-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Implement `src/model/export.rs` as in `.kanban/architecture.md`.

## Constraints
- JSON strings via `serde_json::to_writer(&mut *out, value_str)`; no `serde_json::Value` tree for the set.
- One private writer per format; `export` matches on `format`.

## Boundaries
Only `src/model/export.rs`.

## Acceptance criteria
- [ ] CSV: RFC 4180 — header row; a field with `,`, `"`, CR or LF is quoted and `"` doubled; NULL is an empty field; lines end in `\r\n`
- [ ] TSV: header row; tab, CR, LF in a value become a space; NULL is empty; lines end in `\n`
- [ ] JSON: an array of objects keyed by column name, NULL as `null`, all values as strings (cell text is already formatted); duplicate column names get `_2`, `_3`
- [ ] Markdown: header, `---` row, `|` in values escaped as `\|`, newlines as `<br>`; NULL as `NULL`
- [ ] INSERT: one `INSERT INTO <table> ([c1], [c2]) VALUES (N'…', NULL);` per row, `'` doubled, column names through `quote_ident`
- [ ] `rows: Some(range)` writes only that range; the writer streams row by row (no whole-output `String`)

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.
- Never put a real hostname, user or password in code or tests: use `example.test`, `sa`, `secret`.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).
Never connect to a server on port 1433: on this machine it is a tunnel to a client's server.


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
# P-11 review — test-coverage, round 1

Checked: `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test --lib export` (8 passed). Diff `build...HEAD`: `src/model/export.rs` only.

## Findings

- `src/model/export.rs:152-154` + test `rows_range_writes_a_slice_and_clamps_past_the_last_row` (l.447) — JSON is the only format whose output depends on the range start (`row > first` decides the `,`), yet JSON is only tested with `0..n` and the empty `3..3`. Mutant `row > 0` survives every test and makes `Some(1..3)` emit `[,{…},{…}]`, invalid JSON. Add a JSON case with a non-zero start and ≥2 rows, e.g. `Some(1..3)` → `[{"n":"2"},{"n":"3"}]`.
- `src/model/export.rs:175-191` + test `json_suffixes_duplicate_column_names` (l.401) — the suffix can collide with a real column: columns `v, v_2, v` give keys `v, v_2, v_2`, so a column is lost — the exact failure the AC ("duplicate column names get `_2`, `_3`") exists to prevent. No test covers a name that already looks like a suffix; adding one (`["v","v_2","v"]` must yield three distinct keys) exposes a real defect.
- AC "the writer streams row by row (no whole-output `String`)" — no test. `export_reports_a_writer_that_fails_halfway` (l.460) does not cover it: an implementation that builds the full output in a `String` and calls `write_all` once fails identically there. Add a writer that records the largest single `write` (or bytes written before the last row is reached) and assert it stays bounded by one row, over a result set of many rows.
- `src/model/export.rs:103` — CSV quoting on a bare CR is untested: the only CR value (l.351) also has `\n`, so dropping `'\r'` from the quote set survives. Add a value `"a\rb"` → `"\"a\rb\""`.
- `src/model/export.rs:234` — Markdown bare CR → `<br>` is untested: the test value `p\nq\r\nr` (l.418) only hits `\n` and `\r\n`. Mutant that drops `b'\r'` from the third arm survives and leaves a raw CR in the table. Add `"a\rb"` → `a<br>b`.
- `src/model/export.rs:84,117,199` — header escaping is untested in CSV, TSV and Markdown: replacing `csv_field`/`tsv_field`/`markdown_cell` on the column name with a raw write survives. Column names like `a,b` or `x|y` come from aliases; one header case per format (or one combined test) catches it.




