# A-12 review: architecture (r1)

Scope check: `git diff build...HEAD` touches only `src/model/cell.rs` (M-04's file). `pub fn write_cell(&ColumnData, &mut String) -> bool` unchanged. No Cargo.toml, lib.rs or mod.rs change. No threading code touched. fmt, clippy -D warnings and tests pass.

Findings:
- src/model/cell.rs:51 — `write_float` is a private helper bounded by `Debug`; fine, not over-engineered. Relies on Rust `{:?}` switching to exponent at 1e16 / 1e-5; the doc comment states this. No action.
- src/ui/grid.rs — the card says "the grid truncates for display only", but no display truncation exists in the grid (egui clips by cell width). Not required by the acceptance criteria and out of scope; noted only because removing `MAX_BINARY_BYTES` now puts a 3 000-byte hex string per cell in the arena and the grid draws it. Non-blocking.
- src/model/cell.rs (money test) — money is covered only through `ColumnData::F64`; the shared F64 path means a money column is indistinguishable from float, as the card's AC states. Matches AC.

No actionable defects in this facet.

VERDICT: accept
KANBAN-DONE A-12
