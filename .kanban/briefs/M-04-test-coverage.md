# Review brief M-04 — facet: test-coverage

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

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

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

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
