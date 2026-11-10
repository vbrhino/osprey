# Review brief Q-07 — facet: test-coverage

You review ONE facet of card Q-07. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want results sorted by what the values are, so that 10 comes after 9 and dates sort by time.

## Scope

- new `src/model/sort.rs`, `src/model/mod.rs` declaration

## Out of scope

- the grid header (Q-09)
- running it off the UI thread (Q-25)

## Acceptance criteria

- [ ] `value_kind`: `int`, `bigint`, `smallint`, `tinyint`, `decimal(10,2)`, `numeric`, `float`, `real`, `money`, `smallmoney` → Number; `char(10)`, `varchar(max)`, `nvarchar`, `nchar`, `text`, `ntext`, `xml`, `sysname` → Text; `date`, `datetime`, `datetime2(7)`, `smalldatetime`, `time`, `datetimeoffset` → Date; `bit` → Bit; `uniqueidentifier`, `varbinary` → Other; case-insensitive
- [ ] Number sorts numerically (`9` before `10`, `-2` before `1`, `1.5` between); a cell that does not parse sorts after every number
- [ ] Text compares ignoring case (`apple` before `Banana`); Date, Bit and Other compare the text
- [ ] NULL first ascending, last descending; equal values keep their original order (stable) in both directions
- [ ] 1 000 000 rows of one Number column sort in under 1 s in a release-mode check (`#[ignore]` test or the bench example, reported in the card)


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
