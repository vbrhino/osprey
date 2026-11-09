# Review brief M-06 — facet: test-coverage

You review ONE facet of card M-06. You do not fix anything; you do not commit.

## The card
## Story

As the DB thread, I want to ship rows to the UI in chunks bounded by size and age, so that the first rows show up fast and a million rows do not flood the channel.

## Scope

- `src/db/protocol.rs`: `Command`, `Event`, `Batcher`, tests for `Batcher`

## Out of scope

- the thread itself (M-07)
- tests of the enums

## Acceptance criteria

- [ ] `row_done` returns `None` until `max_rows` complete rows, then `Some` chunk with exactly `max_rows` rows; the next chunk starts empty
- [ ] with `max_age` elapsed since the chunk's first row, `row_done` returns the chunk even if it holds 1 row
- [ ] the age clock starts at the first row of each new chunk, not at the previous flush
- [ ] `flush` returns the remaining rows, or `None` when the current chunk is empty
- [ ] each chunk carries the batcher's columns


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

# M-06 review — test-coverage (r1)

Scope: `git diff build...HEAD` (src/db/protocol.rs only). `cargo fmt --check`, `clippy -D warnings`, `cargo test`: green.
Mutants run on a scratch copy of HEAD.

## Findings

- src/db/protocol.rs:203 (`age_clock_starts_at_the_first_row_of_each_chunk`) — AC3 not pinned. Row b's first `row_done` is at t0+60, the same instant as the previous ship, so "clock starts at previous flush" and "clock starts at first row" give identical results. Mutant `line 114: self.first_row_at = Some(now);` (clock restarts at the ship) passes all 5 tests. Fix: leave a gap between the ship and row b, e.g. ship at t0+60, first `row_done` of b at t0+80, expect `None` at t0+120 (40 ms after b) and `Some` at t0+130. — This is exactly the bug the AC names.
- src/db/protocol.rs:126 — `flush` resetting the age clock is untested. Mutant "delete line 126" passes all tests: the flush test never calls `row_done`, so `first_row_at` is never set. Plausible bug: if M-07 flushes mid-set (e.g. on an idle tick), the next chunk inherits a stale clock and its first row ships at once. Fix: `row_done(t0)`, `flush()`, push a row, `row_done(t0+60)` with max_age 50 → expect `None`.
- src/db/protocol.rs:190-195, 223-236 — the age tests call `row_done` again without completing a new row (a double `row_done` for one row). That breaks the method's own contract ("Marks one row complete"), and the real caller never produces it. The realistic age path is untested: row 1 at t0, row 2 at t0+50 → chunk of 2 rows. Note: in real use a 1-row chunk can only ship by age through a second `row_done`. AC2's "even if it holds 1 row" therefore holds only under misuse or `max_age == 0`. Either test the realistic sequence, or state in the AC/doc that one-row age shipping relies on M-07's tick. — The test hides a gap between the AC and how the API is really used.

No dead or trivial tests. Tests 1, 4 and 5 catch off-by-one at `max_rows`, a lost tail or empty flush, and missing columns on fresh chunks.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
