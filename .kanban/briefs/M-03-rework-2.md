# M-03 — ResultSet: one result set in a single text arena

You implement card M-03 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/M-03-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Implement `src/model/result.rs` exactly as specified in `.kanban/architecture.md` (`ColumnMeta`,
`CapacityError`, `ResultSet` with fields `columns`, `text`, `ends: Vec<u32>`, `nulls: Vec<u64>`).
Acceptance criteria: see the card; each one needs a test.

## Constraints
- `push_cell(write)`: remember `text.len()`, call `write(&mut self.text)`; if it returned false truncate
  `text` back (a NULL writes nothing) and set the null bit; push the end offset (u32, `CapacityError` if
  it does not fit; on error leave `self` unchanged).
- Null bit i: `nulls[i / 64] >> (i % 64) & 1`. Grow `nulls` as cells are added.
- `append(other)`: extend `text`; push `other.ends` shifted by the old text length; copy null bits one
  by one for indices that are set (simple and correct beats clever). Check capacity before mutating.
- `cell(row, col)`: index `row * columns.len() + col`; panic (index out of bounds) if out of range is fine.
- `row_count()`: `ends.len() / columns.len()`, 0 if there are no columns.

## Pointers
- `.kanban/architecture.md` — the interface.

## Boundaries
Only `src/model/result.rs`.

## Acceptance criteria
- [ ] cells pushed for 2 columns × 3 rows read back via `cell(row, col)` in row-major order, including multi-byte UTF-8 text
- [ ] a NULL cell (`write` returns false) reads `None`; an empty string reads `Some("")`
- [ ] `row_count()` counts complete rows only (5 cells pushed into 2 columns → 2)
- [ ] `append` keeps every cell and every NULL of both sides, also when `self` holds a cell count that is not a multiple of 64 (bitset shift)
- [ ] `append` of an empty `ResultSet` leaves `self` unchanged
- [ ] `push_cell`/`append` return `CapacityError` instead of overflowing when text would exceed `u32::MAX` bytes (checked with `u32::try_from`)

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
# M-03 review — test-coverage, round 1

Checked: `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` green (5 passed, 1 ignored). Ignored capacity test run separately (`--release -- --ignored`): passes in 0.8 s.

## Findings

- `src/model/result.rs:221` (`append_keeps_every_cell_and_null_of_both_sides`) — `other` holds 5 cells, all landing in word 1 of `self`'s bitset (indices 70–74), so the shifted bits never cross a 64-bit word boundary and never land in a word `self` has not allocated yet. — Two plausible bugs on the AC's "bitset shift" edge pass the suite:
  1. `null_bit` indexing `nulls[index / 64]` instead of `.get(...)`: after `append`, `nulls` is shorter than `ends` whenever `other`'s trailing cells are non-NULL past `self`'s last word. `cell()` then panics in production, but no default test reads such a cell.
  2. A word-wise shift of `other.nulls` (the obvious optimisation of the bit loop) that drops the carry into the next word.
  Fix: give `other` enough cells (e.g. 70) that its cells run past index 128, with a NULL on each side of that boundary and non-NULL cells after the last allocated word. Then read every cell back as the test already does.

- `src/model/result.rs:271` (`capacity_error_instead_of_wrapping_offsets`) — `#[ignore]`, so the default suite never checks the `CapacityError` AC. The card puts a 4 GiB fill out of scope, so this is acceptable. Note only: the overseer's verify gate should run `cargo test --release -- --ignored` once per card touching `ResultSet`, or the test can rot unseen. Not a rework reason.

Remaining ACs (row-major + UTF-8 read-back, NULL vs `Some("")` + truncation of a rejected write, `row_count` floor + zero columns, empty `append` unchanged) each have a test that fails on the obvious bug: column-major indexing, char offsets, a missing truncate, a missing null bit, divide by zero, or a re-based empty append.



