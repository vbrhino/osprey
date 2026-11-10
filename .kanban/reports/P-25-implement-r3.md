# P-25 implement r3

## Changed

`src/ai/context.rs` only (+12 / −2, commit `dbfdf5e`).

- New test `a_qualified_name_matches_a_schema_written_in_another_case`:
  `SELECT * FROM Sales.Orders` against `[object("SALES","Orders"), object("dbo","Orders")]`, asserting
  exactly `[SALES.Orders]` — the qualified-only case round 2 asked for.
- `names_match_whatever_case_they_are_written_in`: dropped its `JOIN Sales.Orders` reference and its
  comment no longer claims schema coverage — the bare `Orders` in that SQL already brought
  `SALES.Orders` in, which is what hid the schema filter. It now covers name casing, dbo-first and
  dedup only; the new test owns the schema filter.

No production code changed: the finding was a test gap, not a defect.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
Green: clippy no warnings; lib `357 passed; 0 failed; 3 ignored` (360 tests, 20 in `ai::context`),
integration `2 passed`, `43 ignored` live tests. `cargo fmt --check` clean. Not pushed.

Mutation check: `object.schema.eq_ignore_ascii_case(&schema.text)` → `object.schema == schema.text`
now fails `a_qualified_name_matches_a_schema_written_in_another_case` (before this round it survived).

## Left open

- **Tooling hazard, not card content**: `.cargo/config.toml` points every worktree at the shared
  `/Users/rhino/.cache/mssql-ui-target`. A verification run here picked up a test binary built from a
  sibling worktree (345 tests, no `ai::` tests at all, plus a "Blocking waiting for file lock on build
  directory" line). Re-running after `touch src/ai/context.rs`, and again with
  `CARGO_TARGET_DIR=/tmp/p25-target`, both give the correct 360 tests. The board's verify step should
  expect a per-card target dir, or touch a source file first.
- Round 2's open points unchanged: the `RESERVED` table should move to `sql/` (e.g.
  `sql::lex::is_reserved`) when P-15 lands — outside this card's one-file boundary; the dedup
  comparison's case-insensitivity stays untested (the reviewer withdrew it: catalog rows are never two
  spellings of one object).

KANBAN-DONE P-25
