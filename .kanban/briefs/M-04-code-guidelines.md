# Review brief M-04 — facet: code-guidelines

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

Judge only this card's commits: `git diff build...HEAD`, against `## Standards` above and the brief's
Standards section. Idiomatic Rust: borrow instead of clone, no needless `String` allocation on hot paths,
`match` over chains of `if let`, no dead code, no `#[allow(..)]` to silence clippy.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# M-04 review — code-guidelines, round 1

Scope: `git diff build...HEAD` (only `src/model/cell.rs`). `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test -q` (24 passed) are all clean. The file has no `#[allow(..)]`.

## Findings

- `src/model/cell.rs:38,45,52,58,63,71,73` — every date or time cell is formatted with `write!(out, "{}", x.format("…"))`. In chrono 0.4.45, `impl Display for DelayedFormat` (`format/formatting.rs:339-344`) builds a fresh `String`, calls `write_to` into it and then pads it into `out`. That is one heap allocation per formatted piece: two per `datetimeoffset` cell, and one each for the other date and time cells. The strftime pattern is also parsed again on every call. This breaks the acceptance criterion "no intermediate `String`" and the story goal "the hot path never allocates", and date columns are the most common wide columns in a grid. Fix: write the fields directly, for example `write!(out, "{:04}-{:02}-{:02} {:02}:{:02}:{:02}", d.year(), d.month(), d.day(), t.hour(), t.minute(), t.second())`, together with `write_fraction`. The offset can be built from `offset().local_minus_utc()`. A smaller fix is to call `.format(..).write_to(out)`, which removes the allocation but still parses the pattern on each call.
- `src/model/cell.rs:25-31` — `Binary` is the only arm that does its own `Some`/`None` → bool `match`. Every other arm leaves that to a helper (`write_displayed`, `write_guid`, `write_chrono`). Changing `write_binary` to take `Option<&[u8]>` and return `bool`, the same shape as `write_guid`, makes all the arms read alike. This is minor.

## Outside this facet (for the functional or test reviewers)

- `datetime2` and `time` drop trailing zeros (`write_fraction`) instead of printing the stored scale. So a `datetime2(7)` value of `.1234500` shows as `.12345`, while the acceptance criterion says "fraction digits as stored". No test covers this case.
- `Numeric` with scale 0: tiberius's `Debug` writes `{:0pad$}` with `pad = 0`, which looks like it gives `123.0` rather than `123`. I did not run this, and no test covers it.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
