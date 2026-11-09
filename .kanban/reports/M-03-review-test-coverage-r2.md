# M-03 review — test-coverage, round 2

Checked: `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` green (6 passed, 1 ignored); ignored capacity test passes (`--release -- --ignored`, 1.2 s).

r1 findings, verified with mutants in a scratch copy:
- `null_bit` indexing `nulls[index / 64]` instead of `.get`: 2 tests fail (the append test reads cell 199 in an unallocated word; push-only cells no longer grow the bitset, so read-back tests hit it too). Closed.
- Word-wise shift of `other.nulls` that drops the carry: append test fails (other's bits 57/58/60 shifted by 70 cross into words 2/3). Closed.
- `cell_with_a_column_out_of_range_panics`: without the `assert!`, `cell(0, 2)` returns `"c"` with no panic, so the test catches the missing guard.

## Findings

None that block.
- Nit, `src/model/result.rs:257`: `#[should_panic]` has no `expected = "column"`, so any panic passes. Today no other panic is reachable at that point (index 2 < 4 ends). Optional.

VERDICT: accept
KANBAN-DONE M-03
