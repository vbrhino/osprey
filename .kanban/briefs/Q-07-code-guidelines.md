# Review brief Q-07 — facet: code-guidelines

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

Judge only this card's commits: `git diff build...HEAD`, against `## Standards` above and the brief's
Standards section. Idiomatic Rust: borrow instead of clone, no needless `String` allocation on hot paths,
`match` over chains of `if let`, no dead code, no `#[allow(..)]` to silence clippy.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# Q-07 review — code-guidelines (r1)

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` (624 pass) all clean. No `#[allow]`, no dead code.

Findings:

- src/model/sort.rs:~88 (`compare`, Number/Number arm) — `x.partial_cmp(y).unwrap_or(Ordering::Equal)` — `f64::parse` accepts `"nan"`, `"NaN"`, `"inf"`; NaN then compares Equal to everything, which is not a total order. `sort_by` may panic ("does not correctly implement a total order", Rust ≥1.81) or give arbitrary order. Use `x.total_cmp(y)` (no fallback branch), or turn NaN into `Key::Text` in `keys_of`.
- src/model/sort.rs:~52 (`sort_order`) — `keys[(*a) as usize]` — needless parentheses/deref noise; write `keys[*a as usize]`. Also the `if descending { ordering.reverse() } else { ordering }` can be `if descending { ordering.reverse() } else …` kept, but `compare(..)` could take the pair swapped (`let (a, b) = if descending {(b, a)} else {(a, b)}`) — taste, skip.
- src/model/sort.rs:~64 (`Key::Text` doc) — "compared ignoring case in a Text column, as it is in any other" — wrong: only a Text column folds case (the tests say so). Doc misstates behaviour; fix to "Cell text: folded to lower case in a Text column, byte order otherwise; also the unparseable cells of a Number column".
- src/model/sort.rs:~99 (`compare`) — `kind` is re-checked on every comparison (~20M per million rows) and threaded through `compare` only to pick fold vs byte order. Minor hot-path cost, correct as is; optional: encode the choice in the key (e.g. `Key::Folded(&str)` vs `Key::Text(&str)`) so `compare` needs no `kind`. Taste, not a defect.
- src/model/sort.rs:~28 (`value_kind`) — `to_ascii_lowercase()` allocates a `String` per call; not hot (once per column) but `match` on `eq_ignore_ascii_case` or lowercasing only the short prefix is avoidable. Taste.

Only the first finding is a real defect (possible panic / wrong order on `nan`/`inf` text in a Number column); the rest are doc accuracy and taste.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
