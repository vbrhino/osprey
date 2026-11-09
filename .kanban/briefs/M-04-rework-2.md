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


## Rework round 2: fix these review findings (your code is on this branch)

### architecture
# M-04 review — architecture (r1)

Scope check: `git diff build...HEAD` touches only `src/model/cell.rs`; `write_cell(&ColumnData<'_>, &mut String) -> bool` matches `architecture.md` exactly; no new deps, no `mod.rs`/`lib.rs`/`Cargo.toml` change; no threading code. `cargo fmt --check`, `clippy -D warnings`, `cargo test` (24 pass) all green.

## Findings

- `src/model/cell.rs:36,44,51,57,63,72-74` — every date/time cell goes through `write!(out, "{}", x.format(..))`. chrono 0.4.45 `impl Display for DelayedFormat` (`format/formatting.rs:339-344`) does `let mut result = String::new(); self.write_to(&mut result)?; f.pad(&result)` — one heap `String` per date cell. For `datetimeoffset` add a second: `DateTime::format` → `DelayedFormat::new_with_offset` does `offset.to_string()` (`formatting.rs:67`). It also re-parses the strftime pattern on every cell. — Breaks the card's stated goal ("the hot path never allocates") and the AC "no intermediate `String`". `architecture.md` says format every cell once into the arena with no per-cell allocation. A date column of 1M rows means 1M (or 2M) mallocs on the DB thread. Fix: write the fields directly (`write!(out, "{:04}-{:02}-{:02} {:02}:{:02}:{:02}", d.year(), d.month(), …)`, plus `write_fraction`, plus the offset as `{sign}{hh:02}:{mm:02}` from `local_minus_utc()` on `naive_local()`). Or, for the naive types at least, call `.format(..).write_to(out)`, which is public and writes straight into `out`. Add a test that stays green only without the allocation, or say in the doc comment why there is none.

- `src/model/cell.rs:115-128` — `write_chrono` rebuilds a `ColumnData<'static>` from the matched value just to call `T::from_sql` through a higher-ranked `for<'a> FromSql<'a>` bound plus a closure per arm. That is a generic helper with six call sites and six closures, where a plain `T::from_sql(data)` on the original `data`, or a small `match` per arm, would do. — Minor over-engineering: the indirection hides the fact that the conversion is tiberius's own. Simplify while fixing the finding above. Not a rework reason on its own.

## Outside this facet (for the functional / test-coverage reviewers)

- `src/model/cell.rs:31` — `Numeric` `Display` is tiberius's `Debug`: `"{}{}.{:0pad$}"` (`tiberius-0.13.0/src/tds/numeric.rs:217-224`). At scale 0 this prints `123.0`, where SSMS prints `123`. `decimal(p,0)` is common, and no test covers scale 0.
- `src/model/cell.rs:51-52` — `datetime2`/`time`/`datetimeoffset` trim trailing zeros (`.1230000` → `.123`). The AC says "fraction digits as stored", and SSMS prints all `scale` digits. Check this against the AC wording.




### code-guidelines
# M-04 review — code-guidelines, round 1

Scope: `git diff build...HEAD` (only `src/model/cell.rs`). `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test -q` (24 passed) are all clean. The file has no `#[allow(..)]`.

## Findings

- `src/model/cell.rs:38,45,52,58,63,71,73` — every date or time cell is formatted with `write!(out, "{}", x.format("…"))`. In chrono 0.4.45, `impl Display for DelayedFormat` (`format/formatting.rs:339-344`) builds a fresh `String`, calls `write_to` into it and then pads it into `out`. That is one heap allocation per formatted piece: two per `datetimeoffset` cell, and one each for the other date and time cells. The strftime pattern is also parsed again on every call. This breaks the acceptance criterion "no intermediate `String`" and the story goal "the hot path never allocates", and date columns are the most common wide columns in a grid. Fix: write the fields directly, for example `write!(out, "{:04}-{:02}-{:02} {:02}:{:02}:{:02}", d.year(), d.month(), d.day(), t.hour(), t.minute(), t.second())`, together with `write_fraction`. The offset can be built from `offset().local_minus_utc()`. A smaller fix is to call `.format(..).write_to(out)`, which removes the allocation but still parses the pattern on each call.
- `src/model/cell.rs:25-31` — `Binary` is the only arm that does its own `Some`/`None` → bool `match`. Every other arm leaves that to a helper (`write_displayed`, `write_guid`, `write_chrono`). Changing `write_binary` to take `Option<&[u8]>` and return `bool`, the same shape as `write_guid`, makes all the arms read alike. This is minor.

## Outside this facet (for the functional or test reviewers)

- `datetime2` and `time` drop trailing zeros (`write_fraction`) instead of printing the stored scale. So a `datetime2(7)` value of `.1234500` shows as `.12345`, while the acceptance criterion says "fraction digits as stored". No test covers this case.
- `Numeric` with scale 0: tiberius's `Debug` writes `{:0pad$}` with `pad = 0`, which looks like it gives `123.0` rather than `123`. I did not run this, and no test covers it.




### test-coverage
# M-04 review — test-coverage, round 1

Diff judged: `git diff build...HEAD` (src/model/cell.rs only). fmt, clippy, 15 cell tests: green.
Each finding below was confirmed by mutating a scratch copy: the mutant passes all 15 tests.

## Findings

- src/model/cell.rs:136 (`write_fraction`, `{nano:09}`) — no test has a fraction with a leading zero. Mutant `{nano}` (zero padding dropped) passes: `.1234567` → nano 123456700, `.5` → 500000000 are both 9 digits already. In production `13:45:00.05` would show as `13:45:00.5`, and `.0000001` as `.1`, so the AC "fraction digits as stored" breaks silently. Add a time/datetime2 case such as `Time::new(495_000_500_000, 7)` → `13:45:00.05`, plus one at 100 ns → `.0000001`.
- src/model/cell.rs:109 (`bytes.len() > MAX_BINARY_BYTES`) — the boundary is untested. Mutant `>=` passes because the only test uses 1025 bytes. A binary of exactly 1024 bytes would show `…` even though nothing was cut. Add an exactly-1024-byte case that ends in hex with no `…`. Also add a short exact case (e.g. `[0x0A, 0xBC]` → `0x0ABC`) so the nibble order and the full output are pinned, not just a prefix and suffix.
- src/model/cell.rs:103 / test `text_is_appended_to_what_is_already_there` (:347) — the AC "appends to `out` (existing content kept)" is tested only on the `write_displayed` path (I32, and Bit/Numeric in sequence). Mutant `out.clear()` in `write_binary` passes. The binary, guid and chrono paths (`write_chrono` and `write_fraction`, which slices from `mark`) never start from a non-empty `out`. Write Binary, Guid, DateTime2 with a fraction, and DateTimeOffset into a pre-filled `out` and assert the prefix survives (one table-driven test is enough).





### overseer ruling (binding; resolves the "outside this facet" notes)
- Fraction digits: print exactly the column scale, like SSMS. `datetime2(7)` `.1234500` → `.1234500`; `time(7)` 0 ns → `13:45:00.0000000`; `datetime2(0)` → no dot. `datetime` stays 3 digits. Take the scale from the tiberius value (`DateTime2::time().scale()` / `Time::scale()`), write `increments` zero-padded to `scale` digits. Use no chrono `format` at all: write the fields with `write!(out, "{:04}-{:02}-…")`.
- `Numeric` scale 0 prints without a dot: `123`. Do not use its `Display`; write `int_part()` / `dec_part()` yourself (mind negative values with int part 0, e.g. `-0.50`).
- Test each of these.
