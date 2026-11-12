# Review brief F-08 — facet: code-guidelines

You review ONE facet of card F-08. You do not fix anything; you do not commit.

## The card
## Story

As a developer, I want warnings and bad estimates marked on the plan, so that the cause of a slow query stands out.

## Scope

- warnings `PlanAffectingConvert`, `SpillToTempDb`, `NoJoinPredicate`, `ColumnsWithNoStatistics`, `MemoryGrantWarning` per operator; skew `RunTimeInformation @ActualRows` vs `@EstimateRows` ≥ 10× on actual plans

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] a fixture plan for `WHERE varchar_col = N'x'` shows the conversion warning; a list panel names each warning and selects its operator on click
- [ ] skew is flagged only on actual plans
- [ ] live: an actual plan on 14330 with an implicit conversion shows the badge


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`, against `## Standards` above and the brief's
Standards section. Idiomatic Rust: borrow instead of clone, no needless `String` allocation on hot paths,
`match` over chains of `if let`, no dead code, no `#[allow(..)]` to silence clippy.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
