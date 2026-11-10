# Review brief Q-07 — facet: architecture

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

# Q-07 review — architecture (r1)

Checked: `git diff build...HEAD` touches only `src/model/sort.rs` and one `pub mod sort;` line in `src/model/mod.rs`. Public signatures (`ValueKind`, `value_kind`, `sort_order`) match `.kanban/architecture.md`. `cargo fmt --check`, `clippy -D warnings` and the 8 sort tests pass. The release `#[ignore]` check passes (1M rows in about 0.05 s test time). No threading, traits or generics were added.

## Findings

- src/model/sort.rs:70 (`keys_of`) with :91 (`compare`) — `str::parse::<f64>` accepts `"NaN"`, `"inf"` and `"infinity"`. A NaN becomes `Key::Number(NaN)` and `partial_cmp(..).unwrap_or(Equal)` makes NaN "equal" to everything. That is not a total order, and Rust's `sort_by` may panic ("user-provided comparison function does not correctly implement a total order") or return an inconsistent order. A Number column cell reading `NaN` (a float column through a cast or a user query) would crash the UI thread. Fix: use `f64::total_cmp`, or treat non-finite parses as `Key::Text` (unparseable, so after every number). Add a test with `"NaN"` and `"inf"`.

- src/model/sort.rs:96 — Text folding runs `chars().flat_map(char::to_lowercase)` inside every comparison, about n·log n times for a Text column. This meets the card (the 1 s criterion covers Number only) and is not a defect. Precomputing lowercase keys would allocate per row. No change needed.

## Notes (not findings)

- Unparseable Number cells sort after every number ascending and first descending. That is the mirror of the card's "after every number" wording, and it is consistent with NULL.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
