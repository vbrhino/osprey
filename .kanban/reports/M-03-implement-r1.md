# M-03 — implement report (r1)

Branch `kanban/M-03`, commit `2b6a537` — "M-03: ResultSet: one result set in a single text arena". Not pushed.

## Files changed

| File | Content |
|---|---|
| `src/model/result.rs` | only file touched (295 lines): `ColumnMeta`, `CapacityError`, `ResultSet` + `#[cfg(test)] mod tests` (6 tests, 1 `#[ignore]`) |

No other file, no `Cargo.toml`, no new dependency. `git show --stat HEAD` → `1 file changed, 294 insertions(+)`.

## Implementation

- Public surface is exactly `architecture.md`: `new`, `columns`, `row_count`, `push_cell`, `cell`, `append`, `text_bytes`; derives verbatim. Only two private items added: `ResultSet::set_null` and the module-level `null_bit(&[u64], usize)`.
- `push_cell`: remembers `text.len()`, calls `write(&mut self.text)`; a `false` return truncates the arena back to the remembered length **before** the end offset is taken, so a NULL cell's `ends` entry equals the start and a rejected write leaves no bytes behind. `u32::try_from(text.len())` → `CapacityError`, and the arena is truncated back first, so `self` is unchanged on error (`ends`/`nulls` never touched).
- Null bit `i` = `nulls[i / 64] >> (i % 64) & 1`; `set_null` grows `nulls` with `resize(word + 1, 0)` as cells arrive (1 bit/cell, per the memory target). `null_bit` reads through `get`, so a word that was never allocated is read as "not NULL".
- `cell(row, col)` indexes `row * columns.len() + col`, start = `ends[index - 1]` or 0; out of range panics on `ends[index]`.
- `append`: destructures `other`, checks `u32::try_from(base + text.len())` **before** any mutation, then appends the arena, pushes `other.ends` shifted by `base`, and copies set null bits one by one at `first + index`. `ends.last() == text.len()` holds after every `push_cell`/`append`, so the total-length check covers every shifted offset.
- No `unwrap`/`expect` outside tests, no `#[allow(..)]`, every public item (and both `ColumnMeta` fields) has a one-line `///`.

## Tests (each names the bug it catches)

| Test | Bug it catches |
|---|---|
| `cells_read_back_in_row_major_order` (2×3, `日本語`/`héllo ✓`) | column-major index or char-based (not byte-based) offsets |
| `null_reads_none_and_empty_string_reads_some_empty` | NULL and `""` conflated; a write that returns `false` leaves text in the arena |
| `row_count_counts_complete_rows_only` (5 cells / 2 cols → 2) | ceil instead of floor; divide-by-zero without columns |
| `append_keeps_every_cell_and_null_of_both_sides` (70 + 5 cells, nulls at 0,7,…,63 and at other's index 2) | null bits not shifted across the partial 64-bit word (word + bit split) |
| `append_of_empty_result_set_changes_nothing` | append re-bases offsets, clears the arena or touches the bitset |
| `capacity_error_instead_of_wrapping_offsets` — `#[ignore = "fills a 4 GiB arena"]` | `u32` offset wraps instead of returning `CapacityError` past 4 GiB |

Mutation-checked myself (mutate → `cargo test` → restore):

| Mutation | Result |
|---|---|
| `cell` index `col * columns + row` | 4 tests fail ✓ |
| drop the truncate on a `false` write | `null_reads_none…` fails ✓ |
| `row_count` ceil | 2 tests fail ✓ |
| `append` sets null bit at `index` instead of `first + index` | `append_keeps_every_cell_and_null…` fails ✓ |
| drop `u32::try_from` in `push_cell` / in `append` | default suite stays green — only the ignored test catches it (see open points) |

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All three green (`~/.cargo/bin/cargo`, cargo 1.99.1, target dir `/Users/rhino/.cache/mssql-ui-target`):

- `cargo clippy --all-targets -- -D warnings` → `Finished dev profile`, no warnings
- `cargo fmt --check` (run after `cargo fmt`) → clean
- `cargo test -q` → `test result: ok. 5 passed; 0 failed; 1 ignored` (lib); bin and doc tests 0 tests

Capacity test run separately (it allocates 4 GiB, which the card keeps out of the unit suite):

```
cargo test -- --ignored            → 1 passed; 0 failed  (0.92 s, max RSS ≈ 2.98 GB)
```

It fills the arena to exactly `u32::MAX` bytes (that `push_cell` returns `Ok`), then checks that one more byte via `push_cell` and an `append` of a 1-byte set both return `Err(CapacityError)` and leave `text_bytes`/`row_count` unchanged.

## Open points

- AC 6 vs. the card's "out of scope: a test that actually fills 4 GiB": the only way to reach the `u32::try_from` guard is a real >4 GiB arena, so the test exists but is `#[ignore]`d and verified by hand (command and numbers above). If the board wants it in the default run, delete the `#[ignore]` line — it costs ≈ 1 s and 3 GB per `cargo test`.
- `append` does not check that `other` has the same column count: `architecture.md` states "(same column count)" but the fixed signature has no error case for a mismatch, and no AC covers it. `push_cell`/`append` are the only writers, so the caller (`Batcher`, M-06) owns that invariant.
- `cell(row, col)` follows the briefed index formula literally: a `col` beyond `columns.len()` addresses a later row instead of panicking. Per the brief, out-of-range panics are fine; no AC covers a wrong `col`.

KANBAN-DONE M-03
