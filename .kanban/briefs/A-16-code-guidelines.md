# Review brief A-16 — facet: code-guidelines

You review ONE facet of card A-16. You do not fix anything; you do not commit.

## The card
## Story

As a user pasting from Kibana, I want what works there to work here, so that I do not rewrite requests.

## Scope

- path percent-encoded as UTF-8; `"""` triple-quoted strings and indented request lines accepted; index counts from one call; per-request timeout setting and cancel that aborts the socket

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] live: `GET /индекс/_search` reaches the index name intact (create a test index)
- [ ] test: a body with `"""multi
line"""` parses
- [ ] test: `  GET /_cat/health` is a request line
- [ ] test: list_indices sends one count request for N indices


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
