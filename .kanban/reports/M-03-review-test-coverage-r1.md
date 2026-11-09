# M-03 review — test-coverage, round 1

Checked: `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` green (5 passed, 1 ignored). Ignored capacity test run separately (`--release -- --ignored`): passes in 0.8 s.

## Findings

- `src/model/result.rs:221` (`append_keeps_every_cell_and_null_of_both_sides`) — `other` holds 5 cells, all landing in word 1 of `self`'s bitset (indices 70–74), so the shifted bits never cross a 64-bit word boundary and never land in a word `self` has not allocated yet. — Two plausible bugs on the AC's "bitset shift" edge pass the suite:
  1. `null_bit` indexing `nulls[index / 64]` instead of `.get(...)`: after `append`, `nulls` is shorter than `ends` whenever `other`'s trailing cells are non-NULL past `self`'s last word. `cell()` then panics in production, but no default test reads such a cell.
  2. A word-wise shift of `other.nulls` (the obvious optimisation of the bit loop) that drops the carry into the next word.
  Fix: give `other` enough cells (e.g. 70) that its cells run past index 128, with a NULL on each side of that boundary and non-NULL cells after the last allocated word. Then read every cell back as the test already does.

- `src/model/result.rs:271` (`capacity_error_instead_of_wrapping_offsets`) — `#[ignore]`, so the default suite never checks the `CapacityError` AC. The card puts a 4 GiB fill out of scope, so this is acceptable. Note only: the overseer's verify gate should run `cargo test --release -- --ignored` once per card touching `ResultSet`, or the test can rot unseen. Not a rework reason.

Remaining ACs (row-major + UTF-8 read-back, NULL vs `Some("")` + truncation of a rejected write, `row_count` floor + zero columns, empty `append` unchanged) each have a test that fails on the obvious bug: column-major indexing, char offsets, a missing truncate, a missing null bit, divide by zero, or a re-based empty append.

VERDICT: rework
KANBAN-DONE M-03
