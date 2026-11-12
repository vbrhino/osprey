# Review brief A-18 — facet: code-guidelines

You review ONE facet of card A-18. You do not fix anything; you do not commit.

## The card
## Story

As a Redis user with binary keys, I want the tree and commands to handle them, so that one odd key does not break browsing.

## Scope

- keys and arguments carried as bytes and shown escaped; `\xHH` arguments typeable; `#` comment lines skipped

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] live: a binary key does not fail the tree scan and shows escaped
- [ ] `GET "\xff\xfe"` works
- [ ] `# comment` + `PING` runs PING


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
