# P-11 — implement report (r2)

Round 1 verdicts: architecture accept, code-guidelines accept (findings), test-coverage **rework**.
All actionable findings from both reviews are addressed in commit `991115b` (only `src/model/export.rs`).

## Changed

`src/model/export.rs` (+105 / −35):

- `json_keys` — real defect fix: keys are tracked in a `HashSet<String>` and a taken name bumps to the
  next free suffix, so columns `v, v_2, v` now give `v, v_2, v_3` instead of losing a column to a
  duplicate `v_2`. Also no longer O(n²) over columns.
- `write_insert` — the `INSERT INTO <table> ([c1], [c2]) VALUES (` prefix is built once per export and
  written as one `write_all` per row, instead of rebuilt from the ident list per row.
- `export` doc back to the one-line form from `architecture.md`; the streaming/buffering note moved to the
  module doc, which now states that the caller hands a buffered writer (`BufWriter` around a `File`).
  `out` is deliberately not wrapped inside `export` — it stays a pure row writer and the streaming test
  below stays observable.
- `br"<br>"` → `b"<br>"`.
- Tests (8 → 11, covering every test-coverage finding):
  - `json_keys_stay_distinct_when_a_suffix_is_already_taken` — `["v","v_2","v"]` must give three keys.
  - `headers_are_escaped_like_values` — CSV/TSV/Markdown header with aliases `a,b`, `x|y`, `p\tq`.
  - `export_streams_row_by_row_into_the_writer` — 500×3 rows of 200 chars: total bytes exact, largest
    single write == one cell (a whole-output `String` would show one 300 KB write).
  - CSV test gained a bare-CR value `a\rb` → `"a\rb"`; Markdown test gained a bare CR → `<br>`.
  - Range test gained JSON with a non-zero start: `Some(1..3)` → `[{"n":"2"},{"n":"3"}]` (kills the
    `row > 0` mutant that emitted a leading comma).

Not taken: the optional taste finding to merge `write_csv`/`write_tsv` into one `write_delimited` — the
brief fixes "one private writer per format; `export` matches on `format`".

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy `Finished` with no warnings; `test result: ok. 284 passed; 0 failed; 3 ignored` (lib; 11 of
them `model::export::`), plus the integration/example targets ok. No `#[allow(..)]`, no `unwrap`/`expect`
outside tests, no `Cargo.toml` change.

## Left open

- P-12 must wrap its `File` in a `BufWriter` before calling `export` (stated in the module doc); with a
  bare file every field costs a syscall.
- TSV maps each CR and each LF to a space, so a `\r\n` in a value yields two spaces (literal reading of
  the acceptance criterion).
- JSON output is compact with no trailing newline; pretty-printing stays a P-12 choice.
- `Format::ALL`/`extension`/`label` are unused until P-12/P-14 wire the export dialog.

KANBAN-DONE P-11
