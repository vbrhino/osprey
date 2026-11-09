# M-04 — implement report (r3)

Branch `kanban/M-04`, commit `3fe1c3e` — "M-04: print the column scale in fraction digits, numeric without its Display" (on top of r2 `437ebde`). Not pushed.

## Files changed

| File | Content |
|---|---|
| `src/model/cell.rs` | only file touched (91 +, 66 −) |

No other file, no `Cargo.toml`, no new dependency. `git show --stat HEAD` → `1 file changed, 91 insertions(+), 66 deletions(-)`.

## Overseer ruling (binding) — implemented

| Ruling | Implementation |
|---|---|
| fraction = exactly the column scale, from the tiberius value | `write_scale_digits(out, clock: tiberius::time::Time)`: writes `increments % 10^scale` zero-padded to `scale` digits, no point at scale 0. Called with `value.time()` (`datetime2`), `value` (`time`) and `value.datetime2().time()` (`datetimeoffset`). `10u64.checked_pow(scale)` also covers a scale the wire cannot mean (≥ 20) without panicking. |
| `datetime2(7)` `.1234500` → `.1234500`; `time(7)` 0 ns → `13:45:00.0000000`; `datetime2(0)` → no dot | all three are test cases now |
| `datetime` stays 3 digits | `.{millis:03}` from the chrono value |
| no chrono `format` at all, fields with `write!(out, "{:04}-{:02}-…")` | unchanged from r2; `grep -c '\.format(' src/model/cell.rs` → 0 |
| `Numeric` scale 0 without a dot, not through `Display`, mind negatives like `-0.50` | `write_numeric` writes `int_part().unsigned_abs()` / `dec_part().unsigned_abs()` with the sign taken from `value() < 0` (both parts are truncated towards zero), `{:0width$}` with `width = scale`; scale 0 writes the whole part only |
| test each of these | see below |

## Test-coverage r2 defect (suite guarded the wrong rule) — fixed

`datetime2_prints_the_stored_fraction_digits` no longer asserts `.12345`; it now pins the AC form. Cases:

| Test | Cases |
|---|---|
| `datetime2_prints_the_stored_fraction_digits` | scale 7 `.1234567`; scale 7 `.1234500`; scale 3 `.120`; scale 0 `13:45:00` (no dot) |
| `time_prints_exactly_its_scale_digits` (renamed) | scale 1 → `13:45:00.5` (the AC example, now a scale-1 value); scale 7 `.0500000`; scale 7 `.0000001`; scale 7 zero → `.0000000`; scale 0 → `09:05:00` (clock padding) |
| `datetimeoffset_prints_its_offset` | `2026-11-09 14:45:00.5000000 +01:00` |
| `numeric_keeps_the_stored_scale` | `123.4500` (scale 4), `-0.50`, `-0.07` (padding), `-12.34`, `123` (scale 0, no dot) |
| `every_value_is_appended_to_the_text_already_there` | expectations updated to the 7-digit form |

Test helper `seconds_at_scale_7` became `clock(seconds, fraction, scale)` so a case can state its scale.

## One change beyond the ruling (flagged by architecture r2)

`datetime` now **rounds** the 1/300 s ticks to the nearest millisecond (`(nanos + 500_000) / 1_000_000`) instead of truncating: 2 ticks print `.007` as SQL Server and SSMS do, previously `.006`. `datetime` values always end in `.000`, `.003` or `.007`, and the sub-second part of a `datetime` never reaches 999.5 ms, so the rounding cannot carry into the next second. Covered by `datetime_prints_three_fraction_digits` (`.123`, `.007`, `.000`). One-line revert if the board wants truncation.

## Allocation

Still zero per cell. Measured again with a temporary counting `GlobalAlloc` probe (1000 cells into one pre-reserved arena string), then removed:

| Cell | allocations / 1000 cells |
|---|---|
| `datetime2(7)` | 0 |
| `datetimeoffset(7)` | 0 |
| `numeric(18,4)` (new manual path) | 0 |
| `datetime` | 0 |

No allocation test is shipped (a global counting allocator would apply to the whole test binary); the invariant is stated in the `write_cell` doc comment.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All three green (`~/.cargo/bin/cargo`, target dir `/Users/rhino/.cache/mssql-ui-target`):

- `cargo clippy --all-targets -- -D warnings` → `Finished dev profile`, no warnings
- `cargo fmt --check` (after `cargo fmt`) → clean
- `cargo test -q` → `test result: ok. 24 passed; 0 failed; 0 ignored` (lib: 15 cell + 9 batch), bin and doc tests 0

Mutation battery this round: 35 mutants, all killed — fraction not taken below the second, fraction not padded, scale-0 point printed, fraction trimmed; numeric through `Display` (scale 0 and scale > 0), sign from the integer part, fraction not padded; `datetime` truncation instead of rounding, wrong digit count; binary hex case, cap, cap off by one, `>`→`>=`, missing `…`; `out.clear()` in `write_binary`, `write_guid`, `write_day`, `write_offset`, `write_scale_digits` and at the top of `write_cell`; bit, guid case, smalldatetime seconds, date-with-time, clock padding, offset dropped, offset sign, conversion error silent, `I64` narrowed, and the NULL `let-else` guard of `write_time` and `write_datetime2`.

Only one mutant survives by construction: the `Ok(None) => return false` arm inside the six date/time helpers, which is unreachable because NULL is already handled by the `let Some(value) = value else { return false }` guard. Removing that guard instead is killed by `null_of_every_variant_writes_nothing` (verified).

## Open points

- **`datetimeoffset` digits** (unchanged, not ruled on): tiberius' `FromSql for DateTime<FixedOffset>` reads the stored `datetime2` digits as UTC, so a column holding `13:45:00.5 +01:00` prints as `14:45:00.5000000 +01:00`; SSMS shows `13:45:00.5000000 +01:00`. The brief fixes the conversion and the AC only asks for the `+01:00` offset. One-line change if SSMS parity is wanted (render `naive_utc()` and keep the offset).
- The `datetime` millisecond rounding above is my addition beyond the ruling.
- `write_scale_digits` skips the point for a scale ≥ 20 (only reachable from a malformed wire value); no test, it is not a value SQL Server can send.
- `Xml` shares the `Display` path with `String`; no separate test (same bug class as `text_is_written_verbatim`).
- This branch still does not contain M-03, so `write_cell` has no caller yet; M-06/M-08 wire it into `Batcher`/`push_cell`.

KANBAN-DONE M-04
