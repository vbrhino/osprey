# Review brief P-06 — facet: code-guidelines

You review ONE facet of card P-06. You do not fix anything; you do not commit.

## The card
## Story

As a user tuning a query, I want its estimated plan without running it and its actual plan when I run it, so that I see where the cost goes.

## Scope

- `src/db/worker.rs`: `Explain`
- `tests/live.rs`: live tests

## Out of scope

- parsing and showing plans (P-19, P-20)

## Acceptance criteria

- [ ] estimated (`actual: false`): `SET SHOWPLAN_XML ON` alone, then each batch, collecting the single XML cell of each result, then `SET SHOWPLAN_XML OFF` on every path (also after a failing batch); `Plan { xml }` then `QueryDone { total_rows: 0 }`
- [ ] if `SET SHOWPLAN_XML ON` fails, nothing else is sent and the result is `QueryFailed`
- [ ] estimated on a read-only connection: no gate (nothing executes), but inside the backstop transaction
- [ ] actual (`actual: true`): gate and backstop as for `Execute`; `SET STATISTICS XML ON` before, `OFF` after on every path; result sets stream as usual except a set whose only column is `Microsoft SQL Server 2005 XML Showplan`, which is collected into `Plan` instead
- [ ] the cancel flag works for `Explain` as for `Execute`
- [ ] live: estimated plan of `SELECT * FROM sys.objects` is one XML containing `<ShowPlanXML`; actual plan of `SELECT TOP 5 name FROM sys.objects` returns 5 rows and one plan; after either, `SELECT 1` returns rows normally (showplan is off again)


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
