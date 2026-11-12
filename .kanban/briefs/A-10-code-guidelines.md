# Review brief A-10 — facet: code-guidelines

You review ONE facet of card A-10. You do not fix anything; you do not commit.

## The card
## Story

As a user who pasted `https://user:pass@host`, I want the password moved to the keychain, so that it is not stored or shown in plain text.

## Scope

- on save, userinfo of an http(s) host moves to user + keychain; the host is stored without it; `server_name` never contains `@`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] test with `http://u:p@h:9200`: saved host `http://h:9200`, user `u`, password in keychain
- [ ] test: the DbKey server_name has no `@`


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
