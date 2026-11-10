# P-25 review — test-coverage, round 3

Scope: rework commit `dbfdf5e` (tests only) against the round-2 finding. `cargo fmt --check`, `clippy -D warnings` clean; 20 context tests pass.

## Round-2 finding

- Schema-filter case-insensitivity (`src/ai/context.rs:440`): fixed. `a_qualified_name_matches_a_schema_written_in_another_case` qualifies only `Sales.Orders` against `SALES.Orders` + `dbo.Orders`. Both mutations fail it:
  - with a case-sensitive schema compare, nothing matches, so `tables` is empty;
  - with the schema filter dropped, both rows match and `dbo` sorts first.
- The case test no longer claims to cover the schema; it still pins the name compare and the `dbo` sort. No new defect.

## Findings

None.

VERDICT: accept
KANBAN-DONE P-25
