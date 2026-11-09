# Review brief M-04 — facet: architecture

You review ONE facet of card M-04. You do not fix anything; you do not commit.

## The card
## Story

As the DB thread, I want each SQL value formatted once, straight into the arena, the way SSMS shows it, so that the UI never formats and the hot path never allocates.

## Scope

- `src/model/cell.rs`: `write_cell` and tests

## Out of scope

- locale-specific formatting
- column type names (M-08)

## Acceptance criteria

- [ ] NULL of any variant returns false and writes nothing
- [ ] integers and floats print their `Display` form; `Bit` prints `1`/`0`
- [ ] `Numeric` prints its exact decimal (`123.4500` at scale 4, `123` at scale 0, `-0.50`)
- [ ] `Guid` prints uppercase hyphenated (`6F9619FF-8B86-D011-B42D-00C04FC964FF`)
- [ ] `Binary` prints `0x` + uppercase hex, at most the first 1024 bytes, then `…` if longer
- [ ] dates: datetime `2026-11-09 13:45:00.123`, datetime2(7) `2026-11-09 13:45:00.1234500` (exactly scale fraction digits, no dot at scale 0), smalldatetime `2026-11-09 13:45`, date `2026-11-09`, time `13:45:00.5`, datetimeoffset with `+01:00` offset
- [ ] `write_cell` appends to `out` (existing content kept) using `std::fmt::Write`, no intermediate `String`


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. The card fills the file(s) `architecture.md`
assigns to it and implements the exact public signatures listed there; nothing else changes (no other
module, no `Cargo.toml`, no `lib.rs`/`mod.rs` beyond what the card names). Threading rules hold: the UI
never blocks, the DB thread owns the client, channels are `std::sync::mpsc`. Over-engineering (extra
abstractions, traits, generics nobody needs) is a finding as much as a gap.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# M-04 review — architecture (r1)

Scope check: `git diff build...HEAD` touches only `src/model/cell.rs`; `write_cell(&ColumnData<'_>, &mut String) -> bool` matches `architecture.md` exactly; no new deps, no `mod.rs`/`lib.rs`/`Cargo.toml` change; no threading code. `cargo fmt --check`, `clippy -D warnings`, `cargo test` (24 pass) all green.

## Findings

- `src/model/cell.rs:36,44,51,57,63,72-74` — every date/time cell goes through `write!(out, "{}", x.format(..))`. chrono 0.4.45 `impl Display for DelayedFormat` (`format/formatting.rs:339-344`) does `let mut result = String::new(); self.write_to(&mut result)?; f.pad(&result)` — one heap `String` per date cell. For `datetimeoffset` add a second: `DateTime::format` → `DelayedFormat::new_with_offset` does `offset.to_string()` (`formatting.rs:67`). It also re-parses the strftime pattern on every cell. — Breaks the card's stated goal ("the hot path never allocates") and the AC "no intermediate `String`". `architecture.md` says format every cell once into the arena with no per-cell allocation. A date column of 1M rows means 1M (or 2M) mallocs on the DB thread. Fix: write the fields directly (`write!(out, "{:04}-{:02}-{:02} {:02}:{:02}:{:02}", d.year(), d.month(), …)`, plus `write_fraction`, plus the offset as `{sign}{hh:02}:{mm:02}` from `local_minus_utc()` on `naive_local()`). Or, for the naive types at least, call `.format(..).write_to(out)`, which is public and writes straight into `out`. Add a test that stays green only without the allocation, or say in the doc comment why there is none.

- `src/model/cell.rs:115-128` — `write_chrono` rebuilds a `ColumnData<'static>` from the matched value just to call `T::from_sql` through a higher-ranked `for<'a> FromSql<'a>` bound plus a closure per arm. That is a generic helper with six call sites and six closures, where a plain `T::from_sql(data)` on the original `data`, or a small `match` per arm, would do. — Minor over-engineering: the indirection hides the fact that the conversion is tiberius's own. Simplify while fixing the finding above. Not a rework reason on its own.

## Outside this facet (for the functional / test-coverage reviewers)

- `src/model/cell.rs:31` — `Numeric` `Display` is tiberius's `Debug`: `"{}{}.{:0pad$}"` (`tiberius-0.13.0/src/tds/numeric.rs:217-224`). At scale 0 this prints `123.0`, where SSMS prints `123`. `decimal(p,0)` is common, and no test covers scale 0.
- `src/model/cell.rs:51-52` — `datetime2`/`time`/`datetimeoffset` trim trailing zeros (`.1230000` → `.123`). The AC says "fraction digits as stored", and SSMS prints all `scale` digits. Check this against the AC wording.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
