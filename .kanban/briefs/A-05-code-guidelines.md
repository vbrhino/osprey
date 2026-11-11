# Review brief A-05 — facet: code-guidelines

You review ONE facet of card A-05. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want Explain to show a plan and nothing else, also on a writable connection, so that a script cannot execute behind Explain.

## Scope

- `check_estimated_script` applies on every connection, not only guarded ones

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] test: on a writable connection, estimated Explain of `SET SHOWPLAN_XML OFF` + `GO` + `SELECT @@SPID` is refused and nothing runs
- [ ] UAT: the same on a prod profile shows the refusal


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
