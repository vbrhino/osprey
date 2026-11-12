# Review brief A-15 — facet: code-guidelines

You review ONE facet of card A-15. You do not fix anything; you do not commit.

## The card
## Story

As a user of a read-only cluster, I want parameters that store or refresh refused, so that read-only leaves no state behind.

## Scope

- `src/es/readonly.rs`: refuse `refresh`, `keep_on_completion`, `keep_alive`, `wait_for_completion_timeout` query parameters, and the same keys in a JSON body of `_sql`/`_query`; `cursor` requests of `_sql` refused

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] a test per flag (query and body)
- [ ] existing gate tests pass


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
