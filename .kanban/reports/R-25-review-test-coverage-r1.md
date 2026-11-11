# R-25 review — test-coverage, round 1

Checked: `git diff build...HEAD`; `cargo test -q --lib sql_type` passes.

Coverage per criterion:
- AC1: `worker.rs` test table lists all 31 variants with the exact names; asserts `value_kind != Other` for every type outside the opaque set (udt/null/sql_variant/*binary/image/uniqueidentifier = the spec's exceptions). A wrong name (e.g. `Intn` -> "Intn", `Decimaln` -> "decimaln") fails it. The match is exhaustive, so a new driver variant breaks the build.
- AC2: `tests/live.rs` asserts `type_name == "int"` with a comment naming filters and sort. A revert of `columns_of` to `{:?}` fails it. Unit tests cannot cover the `columns_of` wiring (tiberius `Column` has no public constructor), so the live test is the right pin.
- AC3: live suite is a run criterion, not a test; not judged here.

Findings:
- `src/db/worker.rs` (test, `opaque` list) — minor, taste: the opaque set is not asserted to be `Other`, so if `value_kind` later learns e.g. "uniqueidentifier" nobody notices. Not a defect; the spec only requires the non-Other direction.

No actionable defects.

VERDICT: accept

KANBAN-DONE R-25
