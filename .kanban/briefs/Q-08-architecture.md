# Review brief Q-08 — facet: architecture

You review ONE facet of card Q-08. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want filters and a sort on a table turned into safe SQL, so that I can browse a table without typing WHERE clauses.

## Scope

- new `src/sql/table_query.rs`, `src/sql/mod.rs` declaration

## Out of scope

- the filter bar UI (Q-11)
- the app wiring (Q-24)

## Acceptance criteria

- [ ] `TableQuery::new("shop","sales","orders").sql()` is `SELECT TOP (1000) * FROM [shop].[sales].[orders];`
- [ ] filters join with ` AND ` after one `WHERE`; order adds ` ORDER BY [c]` or ` ORDER BY [c] DESC`; filters with an empty value are left out; all filters empty → no WHERE
- [ ] Text Like `ab'c` → `[name] LIKE N'%ab''c%'`; Equals on Text → `[name] = N'ab''c'`; Number `42` → `[qty] = 42`, `-1.5` accepted, `1; DROP` refused with an error naming the column; Date `2026-01-01` → `[d] >= '2026-01-01'` (quote doubled too); Bit accepts only `0`/`1`; Other → `= N'…'`
- [ ] IsNull / IsNotNull ignore the value: `[c] IS NULL`; NotEquals `<>`, AtMost `<=`
- [ ] `Filter::new` picks Like for Text, Equals for Number/Bit/Other (Bit with value `1`), AtLeast for Date; `on_value(.., None, false)` is IsNull, `(.., None, true)` IsNotNull, `(.., Some(v), false)` Equals v, `(.., Some(v), true)` NotEquals v
- [ ] identifiers with `]` are escaped through `catalog::quote_ident`
- [ ] `cycle_order`: same column asc → desc → None; another column → asc


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. The card fills the file(s) `architecture.md`
assigns to it and implements the exact public signatures listed there; nothing else changes (no other
module, no `Cargo.toml`, no `lib.rs`/`mod.rs` beyond what the card names). Threading rules hold: the UI
never blocks, the DB thread owns the client, channels are `std::sync::mpsc`. Over-engineering (extra
abstractions, traits, generics nobody needs) is a finding as much as a gap.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
