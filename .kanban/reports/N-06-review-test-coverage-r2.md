# N-06 review — test-coverage, round 2

Scope: round-1 findings against `b15ae4a`. `cargo fmt --check`, `clippy -D warnings` and `cargo test` are green (8 catalog tests).

## Round-1 findings

- Schemas filter (`catalog.rs:244-255`): fixed. The test now asserts the correlation `o.schema_id = s.schema_id` and the full code list `IN ('U', 'V', 'P', 'PC', 'FN', 'IF', 'TF', 'FS', 'FT')`. Dropping a kind from `KINDS`, or dropping the correlation, now fails the test.
- Database qualification (`:285`, `:301`, odd-name test `:335-354`): fixed. Objects and Columns each assert `[Sales].sys` exactly twice. The odd-name test asserts `[odd]]'b;c].sys` exactly twice for all three nodes. Leaving `sys.schemas`, `sys.columns` or `sys.types` unqualified now fails a test.
- `quote_ident` with several `]` (`:222-229`): fixed. The test adds `a]]b` → `[a]]]]b]` and `]x]` → `[]]x]]]`, so a `replacen(.., 1)` regression fails.

## New defects from the fix

None in this facet. The test changes are tighter versions of the earlier assertions; none was weakened.

## Handoff to N-09

Still not rework; the live test of `children` belongs to N-09. `children` now uses `try_get` through the private `text` helper: a column that is not text becomes `Err` instead of a panic. N-09's live test should cover NULL → `""` and server error → message. Round-1 handoff: the four column-detail strings, asserted exactly.

VERDICT: accept
KANBAN-DONE N-06
