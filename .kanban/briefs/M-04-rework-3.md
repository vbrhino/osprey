# M-04 — Format a SQL value into the cell arena

You implement card M-04 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/M-04-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Implement `pub fn write_cell(data: &tiberius::ColumnData<'_>, out: &mut String) -> bool` in
`src/model/cell.rs`. Returns false (writes nothing) for NULL. Acceptance criteria in the card; each needs a test.

## Constraints
- `match` on every `ColumnData` variant (see the enum, feature `tds73` is on). No wildcard arm that hides a variant.
- Write with `std::fmt::Write` (`write!(out, ...)`); for hex use a lookup on `b"0123456789ABCDEF"`.
- Date/time variants: convert with `tiberius::FromSql` into chrono types
  (`chrono::NaiveDateTime`, `NaiveDate`, `NaiveTime`, `DateTime<FixedOffset>`), then format:
  datetime `%Y-%m-%d %H:%M:%S%.3f`; datetime2 `%Y-%m-%d %H:%M:%S%.f`; smalldatetime `%Y-%m-%d %H:%M`;
  date `%Y-%m-%d`; time `%H:%M:%S%.f`; datetimeoffset `%Y-%m-%d %H:%M:%S%.f %:z`.
  If a conversion fails, write `?`.
- Build test values with `tiberius::ToSql`/`IntoSql` from chrono/uuid values, or construct the variant directly.

## Pointers
- `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tiberius-0.13.0/src/tds/codec/column_data.rs` — the `ColumnData` enum.
- `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tiberius-0.13.0/src/tds/time/chrono.rs` — chrono `FromSql`/`ToSql` impls.
- `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tiberius-0.13.0/src/tds/numeric.rs` — `Numeric` (`Display`, `new_with_scale`).

## Boundaries
Only `src/model/cell.rs`.

## Acceptance criteria
- [ ] NULL of any variant returns false and writes nothing
- [ ] integers and floats print their `Display` form; `Bit` prints `1`/`0`
- [ ] `Numeric` prints its exact decimal (e.g. `123.4500` for scale 4)
- [ ] `Guid` prints uppercase hyphenated (`6F9619FF-8B86-D011-B42D-00C04FC964FF`)
- [ ] `Binary` prints `0x` + uppercase hex, at most the first 1024 bytes, then `…` if longer
- [ ] dates: datetime `2026-11-09 13:45:00.123`, datetime2 `2026-11-09 13:45:00.1234567` (fraction digits as stored, none if zero), smalldatetime `2026-11-09 13:45`, date `2026-11-09`, time `13:45:00.5`, datetimeoffset with `+01:00` offset
- [ ] `write_cell` appends to `out` (existing content kept) using `std::fmt::Write`, no intermediate `String`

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

### overseer ruling (binding; resolves the "outside this facet" notes)
- Fraction digits: print exactly the column scale, like SSMS. `datetime2(7)` `.1234500` → `.1234500`; `time(7)` 0 ns → `13:45:00.0000000`; `datetime2(0)` → no dot. `datetime` stays 3 digits. Take the scale from the tiberius value (`DateTime2::time().scale()` / `Time::scale()`), write `increments` zero-padded to `scale` digits. Use no chrono `format` at all: write the fields with `write!(out, "{:04}-{:02}-…")`.
- `Numeric` scale 0 prints without a dot: `123`. Do not use its `Display`; write `int_part()` / `dec_part()` yourself (mind negative values with int part 0, e.g. `-0.50`).
- Test each of these.


## Rework round 3: fix these review findings (your code is on this branch)

### test-coverage
# M-04 review — test-coverage, round 2

Diff judged: `be948de..437ebde` (src/model/cell.rs). fmt, clippy, 15 cell tests: green.

## Round-1 findings (re-checked by mutating a scratch copy)

| r1 finding | Status | Mutant now killed |
|---|---|---|
| fraction leading zero (`{nano:09}`) | fixed (`time` covers `.05` and `.0000001`) | `{nano}` |
| 1024-byte boundary + exact short binary | fixed (exactly 1024 has no `…`; `0x0ABC`) | `>` → `>=` |
| append only tested on the `write_displayed` path | fixed (`every_value_is_appended_to_the_text_already_there`) | `out.clear()` in `write_binary`, `write_offset`, `write_fraction` |

## New defect introduced by the fix

- src/model/cell.rs:375 (`datetime2_prints_the_stored_fraction_digits`, case `(1_234_500) → "13:45:00.12345"`) — the new case asserts the opposite of the current AC. The AC reads: datetime2(7) `2026-11-09 13:45:00.1234500`, exactly scale fraction digits, no dot at scale 0. The test pins trailing-zero trimming, so it would FAIL on the correct behaviour, and no test covers the AC's form. The `time` cases at :411-414 (`.5`, `.05`, `.0000001` at scale 7) and `datetimeoffset` (`.5` at scale 7) pin the same trimming. The AC revision (brief 21:24:34) came after commit 437ebde (21:24:16), so the implementer could not have known. Still, the suite now guards the wrong rule, which matters because a correct implementation would fail these tests.
  - Fix: make datetime2/time/datetimeoffset print exactly `scale` digits. Then assert `.1234500` at scale 7, a scale-3 value (e.g. `.120`), and a scale-0 value with no dot. Make the `time` example `13:45:00.5` a scale-1 value, and update the `.05`/`.0000001` and append-test expectations to 7 digits.
  - If the overseer meant trimming after all, the AC must change instead of the tests.




