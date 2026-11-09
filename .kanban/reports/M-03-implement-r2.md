# M-03 — implement report (r2)

Branch `kanban/M-03`, commit `51057dc` — "M-03: address review: bitset carry test, column guard, one NULL-bit rule" (on top of r1 `2b6a537`). Not pushed.

## Files changed

| File | Content |
|---|---|
| `src/model/result.rs` | only file touched: 55 insertions, 29 deletions (321 lines total) |

Nothing else: no `Cargo.toml`, no other module, no new dependency.

## Findings landed

| Finding (facet) | Change |
|---|---|
| `append_keeps_every_cell_and_null_of_both_sides` never crossed a 64-bit word boundary and never read past the last stored word — test-coverage, **rework** | test rewritten (`:218`): `self` 70 cells (partial word), `other` 130 cells so the global cell indices run 70…199, past 128 and past 192. NULLs in `self` at 0,7,…,63 and 69; NULLs in `other` at globals 70, **127** (last bit of word 1), **128** (first bit of word 2 — the carry), 130 and 190 (last NULL). Every one of the 200 cells is read back through `cell(row, col)`; four pointed assertions name the edges. Cells 192…199 sit past the last stored word and must read back as `Some`. |
| `cell` doc said "panics when out of range" but `col >= columns.len()` silently read the next row — code-guidelines | `assert!(col < self.columns.len(), …)` before the index is computed (`:73`), so the doc is true in every profile; new `#[should_panic]` test `cell_with_a_column_out_of_range_panics` (`:260`) with 4 cells, so the aliased index is valid and only the guard can fail it. |
| mixed bitset invariant: `push_cell` grew `nulls` for every cell, `append` only for NULLs, `null_bit` needed the `.get()` fallback for the second case — code-guidelines | one rule now: only NULL cells grow the bitset. `set_null(&mut self, index)` lost its `bool` parameter (`:121`), `push_cell` calls it only when the write returned false (`:64`), `null_bit` documents it: "cells past the last stored word are never NULL" (`:131`). Memory stays ≤ 1 bit/cell. |
| `append` did not check its documented "same column count" precondition — architecture | `debug_assert_eq!(self.columns.len(), other.columns.len(), …)` at the top of `append` (`:90`); zero cost in release. No test: a `#[should_panic]` on a `debug_assert` would fail under `cargo test --release`. |
| word-wise null merge instead of the per-cell loop — architecture + code-guidelines (noted, not a defect) | kept the per-cell loop: the brief says "copy null bits one by one … simple and correct beats clever". The new test is the safety net if M-14 profiling replaces it with a word-wise shift. |
| ignored 4 GiB test is code the card lists as out of scope — architecture, code-guidelines, test-coverage | kept (test-coverage: "Not a rework reason"; it is the only thing that can reach the `u32::try_from` guard). For the card log: **AC 6 is checked only by `cargo test -- --ignored`** (`capacity_error_instead_of_wrapping_offsets`, `:288`); the default suite does not cover it. I did not edit the card — the brief bounds me to `src/model/result.rs`. |

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All three green (`~/.cargo/bin/cargo`, cargo 1.99.1, target dir `/Users/rhino/.cache/mssql-ui-target`):

- `cargo clippy --all-targets -- -D warnings` → `Finished dev profile`, no warnings
- `cargo fmt --check` (after `cargo fmt`) → clean
- `cargo test -q` → `test result: ok. 6 passed; 0 failed; 1 ignored` (lib); bin and doc tests 0 tests

Capacity test, both profiles (the test-coverage facet asked for a release run so it cannot rot):

```
cargo test -- --ignored              → 1 passed, 1.25 s
cargo test --release -- --ignored    → 1 passed, 0.68 s (max RSS ≈ 4.4 GB for the whole run)
```

## Mutation checks (mutate → `cargo test -q` → restore; all restored, `git diff` clean)

| Mutation | Result |
|---|---|
| `null_bit` uses `nulls[index / 64]` instead of `.get(…)` | 2 tests fail (append test panics past the last stored word) ✓ |
| word-wise shift of `other.nulls` **without** the carry into the next word | `append_keeps_every_cell_and_null_of_both_sides` fails ✓ |
| drop the `assert!` on `col` | `cell_with_a_column_out_of_range_panics` fails ✓ |
| `cell` index `col * columns + row` | 4 tests fail ✓ |
| drop the truncate on a `false` write | `null_reads_none…` fails ✓ |
| `row_count` ceil | `row_count_counts_complete_rows_only` fails ✓ |
| `append` pushes `other.ends` unshifted | append test fails ✓ |
| drop `u32::try_from` in `push_cell` | default suite stays green — only the ignored test catches it |

## Left open

- AC 6 is only verified by the `#[ignore]`d 4 GiB test (see above); the overseer's verify gate should run `cargo test --release -- --ignored` once per card touching `ResultSet`, and the card log should record that the criterion is not covered by the default suite.
- `append`'s column-count precondition is a `debug_assert` (no error case in the fixed signature); the `Batcher` (M-06) owns building chunks with the right `columns`.
- `cell` still follows the briefed index formula for `row`: a `row` past the end panics on `ends[index]`; a `col` past the last column now panics on the guard instead of aliasing.

KANBAN-DONE M-03
