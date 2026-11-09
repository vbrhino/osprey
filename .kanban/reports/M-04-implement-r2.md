# M-04 — implement report (r2)

Branch `kanban/M-04`, commit `437ebde` — "M-04: format cells without allocating, cover the review gaps" (on top of r1 `be948de`). Not pushed.

## Files changed

| File | Content |
|---|---|
| `src/model/cell.rs` | only file touched (251 +, 110 −): `write_cell` + 11 private helpers + `#[cfg(test)] mod tests` (15 tests, several now table-driven) |

No other file, no `Cargo.toml`, no new dependency. `git show --stat HEAD` → `1 file changed, 251 insertions(+), 110 deletions(-)`.

## How each r1 finding was fixed

| Finding (facet) | Fix | Proof it can fail |
|---|---|---|
| `write!(out, "{}", x.format(..))` allocates a `String` per date cell and re-parses the pattern (architecture, code-guidelines) | Dates and times are now written field by field: `write_day` (`{:04}-{:02}-{:02}`), `write_clock` (`{:02}:{:02}:{:02}`), `write_fraction`, `write_offset` (from `local_minus_utc()`), `datetime` millis as `.{:03}`. No `DelayedFormat` anywhere. | counting-allocator probe (below): 0 allocations per 1000 cells, 3000 with the old code |
| `write_chrono` generic + HRTB + a closure per arm is over-engineered (architecture) | Helper gone. Each date/time variant has its own small function (`write_datetime`, `write_small_datetime`, `write_datetime2`, `write_date`, `write_time`, `write_datetime_offset`) that calls tiberius' `T::from_sql` and renders. No generics, no closures. | — (shape only) |
| `Binary` was the only arm doing its own `Some`/`None` → bool (code-guidelines) | `write_binary(out, Option<&[u8]>) -> bool`, same shape as `write_guid`/`write_numeric`. All arms read alike. | — |
| No fraction with a leading zero; mutant `{nano}` passes (test-coverage) | `time` test now covers `.5`, `.05`, `.0000001` and a single-digit hour (`09:05:00.5`). | mutants `{nano:09}`→`{nano}` and `/10` both killed |
| 1024-byte boundary untested; mutant `>=` passes (test-coverage) | Binary test: `[0x0A,0xBC]` → `0x0ABC` (exact, pins nibble order), exactly 1024 bytes → 2050 chars, ends `FF`, **no** `…`, 1025 bytes → ends `FF…`. | mutant `>`→`>=` killed |
| Append only tested on the `write_displayed` path; `out.clear()` in `write_binary` passes (test-coverage) | New `every_value_is_appended_to_the_text_already_there`: I32, Binary, Guid, DateTime2 with a fraction and DateTimeOffset (negative offset) written into a pre-filled `out`, expected text accumulated. Replaces the old single-path append test. | mutants `out.clear()` in `write_binary`, `write_guid` and `write_day` all killed |
| `Numeric` scale 0 prints `123.0`, SSMS prints `123`; untested (architecture, code-guidelines) | `write_numeric`: scale 0 writes `int_part()` (no point), otherwise tiberius' `Display` (keeps the scale). | mutant "always Display" killed |

## Allocation evidence

No allocation test is shipped (a counting `#[global_allocator]` would apply to the whole test binary). Instead the invariant is stated in the `write_cell` doc comment, and measured with a temporary probe module (counting `GlobalAlloc`, 1000 cells into one pre-reserved arena string), then removed:

| Code | allocations / 1000 cells |
|---|---|
| current (fields written directly) | `datetime2` 0, `datetimeoffset` 0 |
| r1 (`write!(out, "{}", when.format(..))`) | `datetime2` 3000, `datetimeoffset` 0 (its `write_clock` path was already manual — the probe patched only `write_datetime2`) |

## Tests (15, each names the bug it catches)

| Test | Bug it catches |
|---|---|
| `null_of_every_variant_writes_nothing` (all 18 variants) | a variant whose `None` returns true or leaves text in the arena |
| `bit_prints_one_and_zero` | Rust `true`/`false` instead of SSMS `1`/`0` |
| `numbers_print_their_display_form` (U8/I16/I32/I64/F32/F64, incl. `i64::MAX`) | rounding, grouping or narrowing a number |
| `numeric_keeps_the_stored_scale` (`123.4500`, `-0.07`, scale 0 → `123`) | scale dropped, or a point on an integer column |
| `guid_prints_uppercase_hyphenated` | uuid's lowercase `Display` |
| `text_is_written_verbatim` | quoting/escaping text into the grid |
| `binary_prints_uppercase_hex_cut_at_1024_bytes` (2 bytes, exactly 1024, 1025) | lowercase hex, missing `0x`, nibble order, `…` on an uncut value, cap off by one |
| `datetime_prints_three_fraction_digits` | 1/300 s fragments rendered with wrong precision |
| `datetime2_prints_the_stored_fraction_digits` (`.1234567`, `.12345`, whole second → no point) | trailing zeros kept, or a `.` on a whole second |
| `smalldatetime_prints_whole_minutes` | seconds shown for a column that has none |
| `date_prints_the_day_only` | a time of day invented for a `date` |
| `time_prints_its_fraction_without_trailing_zeros` (`.5`, `.05`, `.0000001`, `09:05`) | leading zeros lost, missing hour/minute padding |
| `datetimeoffset_prints_its_offset` | offset missing, or the time printed without it |
| `unrepresentable_value_prints_a_question_mark` (`days = i32::MIN`, offset 900 min) | panic or empty cell on a conversion error |
| `every_value_is_appended_to_the_text_already_there` | any path replacing the arena instead of appending |

Mutation battery (mutate → `cargo test -q --lib` → restore): 23 mutants, **all killed** — fraction padding ×2, binary boundary/cap/hex/ellipsis ×4, `out.clear()` in binary, guid, day and `write_cell` ×4, numeric scale-0 branch, bit, guid lowercase, fraction trim, datetime millis, smalldatetime seconds, date-with-time, clock padding, offset dropped, offset sign, `Err(_) => {}`, `Ok(None) => {}`, `I64` narrowed.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All three green (`~/.cargo/bin/cargo`, target dir `/Users/rhino/.cache/mssql-ui-target`):

- `cargo clippy --all-targets -- -D warnings` → `Finished dev profile`, no warnings
- `cargo fmt --check` (after `cargo fmt`) → clean
- `cargo test -q` → `test result: ok. 24 passed; 0 failed; 0 ignored` (lib: 15 cell + 9 batch), bin and doc tests 0

## Open points

- **Fraction digits.** The AC example `time 13:45:00.5` and "none if zero" force trimming trailing zeros; SSMS prints all `scale` digits (`13:45:00.5000000` for `time(7)`). Implemented as the AC example says, and pinned by a test (`.1234500` → `.12345`). Printing the stored scale would need the `scale` field of the variant, which the briefed `FromSql`→chrono conversion throws away — a board decision, not made here.
- **`datetimeoffset` digits.** tiberius' `FromSql for DateTime<FixedOffset>` treats the stored `datetime2` digits as UTC, so a column holding `13:45:00.5 +01:00` prints as `14:45:00.5 +01:00`; SSMS shows `13:45:00.5 +01:00`. The brief fixes the conversion and the AC only asks for the `+01:00` offset, so it is implemented as briefed; the test pins the current behaviour and says why. One-line change if SSMS parity is wanted (render `naive_utc()` and keep the offset).
- No allocation test in the suite (would need a global counting allocator for the whole test binary); the invariant is in the `write_cell` doc comment and backed by the probe numbers above.
- `Xml` shares the `Display` path with `String`; no separate test (same bug class as `text_is_written_verbatim`).
- This branch still does not contain M-03, so `write_cell` has no caller yet; M-06/M-08 wire it into `Batcher`/`push_cell`.

KANBAN-DONE M-04
