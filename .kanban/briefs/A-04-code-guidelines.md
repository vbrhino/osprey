# Review brief A-04 — facet: code-guidelines

You review ONE facet of card A-04. You do not fix anything; you do not commit.

## The card
## Story

As a user of a protected profile, I want its rows never sent to a cloud AI provider, also after the connection closed, so that the local-only promise holds.

## Scope

- `ai_local_only` read from the stored profile of `tab.profile_id`; unknown profile → local-only (fail closed)

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] test: local-only profile, run, disconnect → non-local providers are not listed and a request through one is refused
- [ ] test: a tab whose profile was deleted counts as local-only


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
