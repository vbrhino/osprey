# M-04 — implement report (r1)

Branch `kanban/M-04`, commit `be948de` — "M-04: Format a SQL value into the cell arena". Not pushed.

## Files changed

| File | Content |
|---|---|
| `src/model/cell.rs` | only file touched (356 +): `write_cell` + 5 private helpers + `#[cfg(test)] mod tests` (15 tests) |

No other file, no `Cargo.toml`, no new dependency. `git show --stat HEAD` → `1 file changed, 356 insertions(+)`.

## Implementation

- Public surface is exactly `architecture.md`: `pub fn write_cell(data: &tiberius::ColumnData<'_>, out: &mut String) -> bool`. Private items: `MAX_BINARY_BYTES`, `HEX_DIGITS`, `write_displayed`, `write_guid`, `write_binary`, `write_chrono`, `write_fraction`.
- `match` covers all 18 `ColumnData` variants of tiberius 0.13 (`tds80` → `tds73` is on), no wildcard arm; adding a variant breaks the build.
- Everything is written straight into `out` with `std::fmt::Write`; chrono values go through `DelayedFormat` (`write!(out, "{}", when.format(..))`), so no intermediate `String` and no per-cell allocation.
- `write_chrono` rebuilds the temporal variant as `ColumnData<'static>` (`ColumnData::DateTime2(*value)` — those variants hold only `Copy` scalars) because `FromSql::from_sql` takes `&ColumnData<'static>` and the incoming `ColumnData<'_>` borrows. That keeps the conversion on tiberius' own `FromSql` path as the brief asks. Stack-only, no copy of payload data.
- Conversion failure writes `?` and returns true (a value that cannot be represented is not a NULL).
- Binary: `0x` + uppercase hex from the `b"0123456789ABCDEF"` lookup, `take(MAX_BINARY_BYTES)`, `…` only when `len > 1024`.

## Two deliberate deviations from the brief's format strings

1. **`%.f` does not print the stored fraction digits.** chrono trims the fraction only at 3/6/9-digit boundaries: `%.f` renders `0.1234567` as `.123456700` and `0.5` as `.500`. The card's AC says datetime2 `2026-11-09 13:45:00.1234567` (fraction digits as stored, none if zero) and time `13:45:00.5`, which `%.f` cannot produce. So `write_fraction` writes 9 digits and truncates the trailing zeros itself (nothing for a whole second). Applied to `datetime2`, `time` and `datetimeoffset`; `datetime` keeps the briefed `%.3f` (three digits, SSMS behaviour for 1/300 s).
2. **`datetimeoffset` prints the time tiberius gives it.** tiberius' `FromSql for DateTime<FixedOffset>` treats the stored `datetime2` digits as UTC (`from_naive_utc_and_offset`), so a column holding `13:45:00.5 +01:00` comes back as `14:45:00.5 +01:00`. The brief fixes the conversion (FromSql → `DateTime<FixedOffset>`) and the AC only asks for the `+01:00` offset, so the card implements that; SSMS would show `13:45:00.5 +01:00`. One-line change if the board wants SSMS-identical digits: format `when.naive_utc()` instead of `when` and keep `%:z`. Flagged, not decided here.

## Tests (15, each names the bug it catches)

| Test | Bug it catches |
|---|---|
| `null_of_every_variant_writes_nothing` (all 18 variants) | a variant whose `None` returns true or leaves text in the arena |
| `bit_prints_one_and_zero` | Rust `true`/`false` instead of SSMS `1`/`0` |
| `numbers_print_their_display_form` (U8/I16/I32/I64/F32/F64, incl. `i64::MAX`) | rounding, grouping or narrowing a number |
| `numeric_keeps_the_stored_scale` (`123.4500`, `-0.07`) | scale dropped → `123.45` |
| `guid_prints_uppercase_hyphenated` | uuid's lowercase `Display` |
| `text_is_written_verbatim` | quoting/escaping text into the grid |
| `binary_prints_uppercase_hex_cut_at_1024_bytes` (1025 bytes) | lowercase hex, missing `0x`, cap off by one, missing `…` |
| `datetime_prints_three_fraction_digits` | 1/300 s fragments rendered with wrong precision |
| `datetime2_prints_the_stored_fraction_digits` (`.1234567`, whole second → no point) | trailing zeros kept, or a `.` on a whole second |
| `smalldatetime_prints_whole_minutes` | seconds shown for a column that has none |
| `date_prints_the_day_only` | a time of day invented for a `date` |
| `time_prints_its_fraction_without_trailing_zeros` (`13:45:00.5`) | `time(7)` printed as `.5000000` |
| `datetimeoffset_prints_its_offset` | offset missing, or the time printed as UTC without it |
| `unrepresentable_date_prints_a_question_mark` (`days = i32::MIN`) | panic or empty cell on a conversion error |
| `text_is_appended_to_what_is_already_there` | `write_cell` replacing the arena instead of appending |

Mutation-checked (mutate → `cargo test -q --lib` → restore), 16 mutations, all killed:

| Mutation | Killed by |
|---|---|
| `Bit` through `Display`/always `1` | bit |
| guid `{id:x}` lowercase | guid |
| hex lookup lowercase, drop `…`, cap `+1` | binary (3×) |
| drop the fraction truncation | datetime2, time, datetimeoffset |
| `time` through chrono `%.f` | time |
| `datetime` `%.3f` → `%.f` | datetime |
| smalldatetime `%H:%M` → `%H:%M:%S` | smalldatetime |
| date `%Y-%m-%d` → `%Y-%m-%d %H:%M:%S` | date |
| drop the `%:z` write | datetimeoffset |
| `Err(_) => {}` (no `?`) | unrepresentable_date |
| `Ok(None) => {}` (NULL returns true) | null_of_every_variant |
| `out.clear()` at the top of `write_cell` | append + 4 others |
| `I64` narrowed to `i32` | numbers |

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All three green (`~/.cargo/bin/cargo`, target dir `/Users/rhino/.cache/mssql-ui-target`):

- `cargo clippy --all-targets -- -D warnings` → `Finished dev profile`, no warnings
- `cargo fmt --check` (after `cargo fmt`) → clean
- `cargo test -q` → `test result: ok. 24 passed; 0 failed; 0 ignored` (lib: 15 cell + 9 batch), bin and doc tests 0

## Open points

- The two format deviations above (fraction trimming, `datetimeoffset` digits). The trimming is needed to meet the AC; the offset digits follow the briefed conversion and are arguably wrong for SSMS parity — the board decides.
- `Numeric` with scale 0 prints `8.0` (tiberius' `Display`), SSMS prints `8`. Not covered by an AC, so left as the driver prints it; no test asserts it.
- `Xml` is written through the same `Display` path as `String` (`XmlData: Display`); no separate test, it is the same bug class as `text_is_written_verbatim`.
- This branch does not contain M-03 (`src/model/result.rs` is still the stub), so `write_cell` has no caller yet; M-06/M-08 wire it into `Batcher::current()`/`push_cell`.

KANBAN-DONE M-04
