# Review brief A-12 — facet: code-guidelines

You review ONE facet of card A-12. You do not fix anything; you do not commit.

## The card
## Story

As a user who exports money and binary data, I want exact values, so that exports are correct.

## Scope

- money/smallmoney rendered from the wire integer with 4 decimals
- binary kept in full in the model (the grid truncates for display only)
- floats with shortest round-trip, exponent for very large/small

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] test: money renders from the driver value rounded to 4 decimals (exact for |x| < 9×10^11; tiberius decodes money to f64 before the app sees it); a test with `123456789.1234` renders exactly
- [ ] test: a 3 000-byte varbinary exports in full
- [ ] test: `1e300` renders as `1e300`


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
